//! Asking RDAP: IANA's bootstrap registry first (kept a day), then the registry's server, from
//! the name asked up to its nearest parent the registry holds.

use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::time::{Duration, Instant};

use reqwest::StatusCode;

use super::model::{BOOTSTRAP, Bootstrap, Registration, domain, error_words};
use crate::deployment::dns::zone::model::{plain, zone_candidates};

/// How long one call may take.
pub const DEADLINE: Duration = Duration::from_secs(8);
/// How many redirects one question follows (RFC 7480 §5.2).
pub const REDIRECTS: usize = 3;
/// How long the bootstrap registry is kept before it is fetched again.
const KEPT: Duration = Duration::from_secs(24 * 60 * 60);
/// The largest answer read.
const MOST: usize = 2 * 1024 * 1024;

/// What RDAP said of a domain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lookup {
    /// The registry answered: the registration, and the URL that answered.
    Found {
        registration: Registration,
        source: String,
    },
    /// The registry holds no registration of the name or any parent of it.
    NotRegistered { registry: String },
    /// No RDAP service over HTTPS serves its top-level domain, as IANA's registry says.
    NoService { tld: String },
    /// A server did not answer, or answered what does not read: in words.
    Failed(String),
}

/// The hub's RDAP client.
#[derive(Default)]
pub struct Rdap {
    bootstrap: Mutex<Option<(Instant, Arc<Bootstrap>)>>,
    http: OnceLock<reqwest::Client>,
    /// Tests send every call here: the bootstrap file at `<base>/dns.json`, and the registries
    /// it names under it, over plain HTTP.
    base: RwLock<Option<String>>,
}

/// The answer to one GET: its status and body, after any redirect.
struct Got {
    status: StatusCode,
    text: String,
    url: String,
}

impl Rdap {
    /// Send every call to `base`, for the tests.
    #[cfg(test)]
    pub(crate) fn send_to(&self, base: &str) {
        *self.base.write().expect("rdap base lock") = Some(base.trim_end_matches('/').to_string());
        *self.bootstrap.lock().expect("rdap bootstrap lock") = None;
    }

    fn base(&self) -> Option<String> {
        self.base.read().expect("rdap base lock").clone()
    }

    fn client(&self) -> Result<&reqwest::Client, String> {
        if let Some(http) = self.http.get() {
            return Ok(http);
        }
        let http = reqwest::Client::builder()
            .timeout(DEADLINE)
            .redirect(reqwest::redirect::Policy::none())
            .user_agent("hub")
            .build()
            .map_err(|error| format!("no HTTP client for RDAP: {error}"))?;
        Ok(self.http.get_or_init(|| http))
    }

    /// Whether `url` may be asked: HTTPS (RFC 7480 §4.1), or under the tests' stand-in.
    fn allowed(&self, url: &str) -> bool {
        url.starts_with("https://")
            || self
                .base()
                .is_some_and(|base| url.starts_with(&format!("{base}/")))
    }

    /// `url`, following at most [`REDIRECTS`] redirects to an allowed URL.
    async fn get(&self, url: &str) -> Result<Got, String> {
        let http = self.client()?;
        let mut url = url.to_string();
        for _ in 0..=REDIRECTS {
            if !self.allowed(&url) {
                return Err(format!(
                    "{url} is not an https:// address, so it was not asked"
                ));
            }
            let response = http
                .get(&url)
                .header(
                    reqwest::header::ACCEPT,
                    "application/rdap+json, application/json",
                )
                .send()
                .await
                .map_err(|error| {
                    if error.is_timeout() {
                        format!("{url} did not answer within {} seconds", DEADLINE.as_secs())
                    } else {
                        format!("{url} could not be reached: {}", error.without_url())
                    }
                })?;
            let status = response.status();
            if status.is_redirection() {
                let next = response
                    .headers()
                    .get(reqwest::header::LOCATION)
                    .and_then(|value| value.to_str().ok())
                    .and_then(|location| reqwest::Url::parse(&url).ok()?.join(location).ok())
                    .ok_or_else(|| format!("{url} redirected without saying where"))?;
                url = next.to_string();
                continue;
            }
            let bytes = response
                .bytes()
                .await
                .map_err(|error| format!("{url} answered, then broke off: {error}"))?;
            if bytes.len() > MOST {
                return Err(format!("{url} answered more than {MOST} bytes"));
            }
            return Ok(Got {
                status,
                text: String::from_utf8_lossy(&bytes).into_owned(),
                url,
            });
        }
        Err(format!("{url} redirected more than {REDIRECTS} times"))
    }

    /// IANA's bootstrap registry, fetched at most once a day.
    async fn registry(&self) -> Result<Arc<Bootstrap>, String> {
        if let Some((at, kept)) = self.bootstrap.lock().expect("rdap bootstrap lock").clone()
            && at.elapsed() < KEPT
        {
            return Ok(kept);
        }
        let url = match self.base() {
            Some(base) => format!("{base}/dns.json"),
            None => BOOTSTRAP.to_string(),
        };
        let got = self.get(&url).await?;
        if !got.status.is_success() {
            return Err(format!(
                "IANA's RDAP bootstrap file answered {}",
                got.status
            ));
        }
        let parsed = Arc::new(Bootstrap::parse(&got.text)?);
        *self.bootstrap.lock().expect("rdap bootstrap lock") =
            Some((Instant::now(), parsed.clone()));
        Ok(parsed)
    }

    /// The registration of `name`, or of its nearest parent the registry holds (`app.example.com`
    /// is registered as `example.com`): each asked in turn, from `name` up to two labels.
    pub async fn lookup(&self, name: &str) -> Lookup {
        let name = plain(name);
        if !name.split('.').all(|label| {
            !label.is_empty()
                && label
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        }) {
            return Lookup::Failed(format!(
                "{name:?} is not a name RDAP is asked about: give it in letters, digits and hyphens (an internationalized name in its xn-- form)"
            ));
        }
        let tld = name.rsplit('.').next().unwrap_or_default().to_string();
        let registry = match self.registry().await {
            Ok(registry) => registry,
            Err(why) => return Lookup::Failed(why),
        };
        let mut asked = String::new();
        for candidate in zone_candidates(&name) {
            let bases: Vec<String> = registry
                .bases(&candidate)
                .into_iter()
                .filter(|base| self.allowed(base))
                .collect();
            let Some(base) = bases.first() else {
                return Lookup::NoService { tld };
            };
            let url = format!("{}/domain/{candidate}", base.trim_end_matches('/'));
            let got = match self.get(&url).await {
                Ok(got) => got,
                Err(why) => return Lookup::Failed(why),
            };
            asked = base.clone();
            match got.status {
                StatusCode::OK => {
                    return match domain(&got.text) {
                        Ok(registration) => Lookup::Found {
                            registration,
                            source: got.url,
                        },
                        Err(why) => Lookup::Failed(format!("{}: {why}", got.url)),
                    };
                }
                StatusCode::NOT_FOUND => continue,
                StatusCode::TOO_MANY_REQUESTS => {
                    return Lookup::Failed(format!(
                        "{} is limiting how often it is asked (429); try again in a minute",
                        got.url
                    ));
                }
                status => {
                    let words = error_words(&got.text);
                    return Lookup::Failed(format!(
                        "{} answered {status}{}",
                        got.url,
                        if words.is_empty() {
                            String::new()
                        } else {
                            format!(": {words}")
                        }
                    ));
                }
            }
        }
        Lookup::NotRegistered { registry: asked }
    }
}
