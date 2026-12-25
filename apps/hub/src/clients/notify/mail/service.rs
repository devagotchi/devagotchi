//! Mail's operations: the one sender every part of the hub calls ([`Mail`]), the way of sending
//! chosen (the email provider in use, else the install's own server), each send kept, and the
//! seam to the providers: every SMTP entry through [`smtp`](super::smtp), every API entry through
//! its adapter in [`ADAPTERS`], each opened with the entry and its credentials alone
//! (`.ai/ops/patterns/integration.md`), so a customer's own key (the connections' `email_send`)
//! opens the same adapter as the service's.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, RwLock};

use devagotchi_contracts::BridgeResult;
use devagotchi_providers::{Connect, Kind, Provider, placeholders};

use super::model::{
    Adapter, Failure, MailError, MailInUse, MailSendRow, MailSource, Outgoing, Purpose, Sender,
    Sent, masked,
};
use super::{
    amazon_ses, brevo, mailgun, mailjet, postmark, resend, sendgrid, smtp, sparkpost, store,
};
use crate::engine::config::HubConfig;
use crate::engine::store::{Store, secs, transaction, unsecs};
use crate::ops::providers::service::Providers;
use crate::ops::providers::vendor::{self, Answer, Vendor};

/// How an API adapter is made from its vendor's API.
type Open = fn(Vendor) -> Box<dyn Adapter>;

/// Every HTTP API adapter, by its entry's id in the email catalog. Every SMTP entry, a preset or
/// a custom server, opens [`smtp`] instead.
const ADAPTERS: [(&str, Open); 10] = [
    (amazon_ses::ID, amazon_ses::open),
    (brevo::ID, brevo::open),
    (mailgun::ID, mailgun::open),
    (mailgun::EU, mailgun::open),
    (mailjet::ID, mailjet::open),
    (postmark::ID, postmark::open),
    (resend::ID, resend::open),
    (sendgrid::ID, sendgrid::open),
    (sparkpost::ID, sparkpost::open),
    (sparkpost::EU, sparkpost::open),
];

/// Whether the hub sends through `provider`: an email entry reached over SMTP or by an adapter.
pub fn supports(provider: &Provider) -> bool {
    provider.kind == Kind::Email
        && (matches!(provider.connect, Connect::Smtp { .. })
            || ADAPTERS.iter().any(|(id, _)| *id == provider.id))
}

/// `provider`'s way of sending with `credentials` (by the entry's ids); `base` sends an API's
/// calls elsewhere (a test's stand-in).
pub fn open(
    provider: &Provider,
    credentials: &BTreeMap<String, String>,
    base: Option<&str>,
) -> Result<Box<dyn Adapter>, MailError> {
    if provider.kind != Kind::Email {
        return Err(MailError::new(
            Failure::NotSetUp,
            format!("{} does not send email.", provider.name),
        ));
    }
    if let Connect::Smtp { .. } = provider.connect {
        return Ok(smtp::open(smtp::Server::from_entry(provider, credentials)?));
    }
    let Some((_, open)) = ADAPTERS.iter().find(|(id, _)| *id == provider.id) else {
        return Err(MailError::new(
            Failure::NotSetUp,
            format!("The hub cannot send through {} yet.", provider.name),
        ));
    };
    let http = vendor::client().map_err(|error| {
        MailError::new(
            Failure::Unreachable,
            format!("No HTTP client for {}: {error}", provider.name),
        )
    })?;
    let api = Vendor::open(http, provider, credentials, base)
        .map_err(|why| MailError::new(Failure::AuthRefused, why))?;
    Ok(open(api))
}

/// One message through `provider` with `credentials`, whoever's they are: what the connections'
/// `email_send` sends a customer's mail with, on the customer's own key.
pub async fn send_through(
    provider: &Provider,
    credentials: &BTreeMap<String, String>,
    base: Option<&str>,
    message: &Outgoing,
) -> Result<Sent, MailError> {
    open(provider, credentials, base)?.send(message).await
}

/// A vendor's answer that did not send, as `failure`, in the vendor's own words (`said`, its codes
/// and messages, scrubbed of every secret) with `next`, what to do.
pub(crate) fn not_sent(
    api: &Vendor,
    answer: &Answer,
    failure: Failure,
    said: &str,
    next: &str,
) -> MailError {
    let name = api.name();
    let status = answer.status.as_u16();
    let said = if said.trim().is_empty() {
        String::new()
    } else {
        format!(": {}", api.scrub(said.trim()))
    };
    let words = match failure {
        Failure::AuthRefused => format!("{name} refused the key ({status}{said}). {next}"),
        Failure::SenderRefused => {
            format!("{name} refused the address mail is sent as ({status}{said}). {next}")
        }
        Failure::MailboxRefused => format!("{name} refused the recipient ({status}{said}). {next}"),
        Failure::RateLimited => format!(
            "{name} is limiting what is sent ({status}{said}), still after {} tries. Try again in a while.",
            vendor::MAX_ATTEMPTS
        ),
        _ => format!("{name} did not send it ({status}{said}). {next}"),
    };
    MailError::new(failure, words.trim().to_string())
}

/// The kind a vendor's status says when its words say nothing more particular.
pub(crate) fn failure_of(answer: &Answer) -> Failure {
    match answer.status.as_u16() {
        401 | 403 => Failure::AuthRefused,
        420 | 429 => Failure::RateLimited,
        _ => Failure::Rejected,
    }
}

/// What the operator does about `failure`: `key` for a refused key, `sender` for a refused
/// sender, nothing more for the rest (the vendor's words say it).
pub(crate) fn next_for(failure: Failure, key: &'static str, sender: &'static str) -> &'static str {
    match failure {
        Failure::AuthRefused => key,
        Failure::SenderRefused => sender,
        _ => "",
    }
}

/// A vendor that could not be reached.
pub(crate) fn unreachable(why: String) -> MailError {
    MailError::new(Failure::Unreachable, why)
}

/// The test a person sends from Settings › Email: its subject and body, saying plainly what it is.
pub fn test_letter(product: &str, public_url: &str, sent_from: &str) -> (String, String) {
    let public_url = public_url.trim_end_matches('/');
    (
        format!("{product} test email"),
        format!(
            "This is a test email from {product} at {public_url}: it can send email.\n\n\
It was sent from {sent_from}. If you did not ask for it, tell whoever runs the service. Nothing \
in this email does anything.\n"
        ),
    )
}

/// The install's own mail server (`auth.email`), from its URL and password as the hub reads them
/// at start.
struct Seed {
    server: smtp::Server,
    from: String,
}

/// The way mail goes out now.
#[derive(Clone)]
struct Current {
    view: MailInUse,
    adapter: Arc<dyn Adapter>,
    /// The sender an SMTP account signs in as, when its username is an address.
    signs_in_as: Option<String>,
}

/// The hub's one sender.
#[derive(Default)]
pub struct Mail {
    store: Option<Store>,
    config: Option<Arc<HubConfig>>,
    seed: Option<Seed>,
    current: RwLock<Option<Current>>,
    /// The last send's time and, when it failed, why: `/healthz`'s `mail`.
    last: Mutex<Option<(u64, Option<MailError>)>>,
    /// Tests send every API call to a stand-in here.
    base: RwLock<Option<String>>,
}

impl Mail {
    /// No way of sending: a hub without its own accounts, or a test that sends nothing.
    pub fn off() -> Self {
        Self::default()
    }

    /// The hub's sender, keeping each send in `store`, with the install's own server when the
    /// config names one (`auth.email`: its URL and password read now, from the environment or a
    /// 0600 file, so one that is missing stops the start). Put in force by [`Mail::apply`].
    pub fn new(store: Option<Store>, config: Arc<HubConfig>) -> Result<Self, String> {
        let seed = match config.sign_ins().1 {
            None => None,
            Some(email) => {
                let url = match (&email.smtp_url, &email.smtp_url_env) {
                    (Some(url), _) => url.clone(),
                    (None, Some(variable)) => std::env::var(variable)
                        .map_err(|_| format!("auth.email: {variable} is not set"))?,
                    (None, None) => return Err("auth.email: no smtp_url".into()),
                };
                let password = match (&email.password_env, &email.password_file) {
                    (Some(variable), _) => Some(
                        std::env::var(variable)
                            .map_err(|_| format!("auth.email: {variable} is not set"))?,
                    ),
                    (None, Some(path)) => Some(
                        crate::identity::auth::read_private(path, "auth.email password_file")
                            .map_err(|error| error.message)?
                            .trim_end_matches(['\r', '\n'])
                            .to_string(),
                    ),
                    (None, None) => None,
                };
                Some(Seed {
                    server: smtp::Server::from_url(&url, password)
                        .map_err(|why| format!("auth.email: {why}"))?,
                    from: email.from.clone(),
                })
            }
        };
        let mail = Self {
            store,
            config: Some(config),
            seed,
            ..Self::default()
        };
        mail.set(mail.seeded());
        Ok(mail)
    }

    #[cfg(test)]
    pub(crate) fn send_api_to(&self, base: &str) {
        *self.base.write().unwrap_or_else(|p| p.into_inner()) = Some(base.to_string());
    }

    fn base(&self) -> Option<String> {
        self.base.read().unwrap_or_else(|p| p.into_inner()).clone()
    }

    fn set(&self, current: Option<Current>) {
        *self.current.write().unwrap_or_else(|p| p.into_inner()) = current;
    }

    fn now(&self) -> Option<Current> {
        self.current
            .read()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }

    /// The install's own server as the way of sending.
    fn seeded(&self) -> Option<Current> {
        let seed = self.seed.as_ref()?;
        let adapter: Arc<dyn Adapter> = Arc::from(smtp::open(seed.server.clone()));
        Some(Current {
            view: MailInUse {
                source: MailSource::Install,
                provider: "smtp".into(),
                provider_name: "This server's mail server".into(),
                account: None,
                label: "Set at install".into(),
                summary: adapter.describe(),
                settings: BTreeMap::new(),
                secrets: Vec::new(),
            },
            adapter,
            signs_in_as: None,
        })
    }

    /// Put in force the email provider in use (Settings › Email or › Providers), else the
    /// install's own server. Run when the hub starts and after each change of the providers. A
    /// provider that cannot be opened leaves the install's server in force and says why.
    pub async fn apply(&self, providers: Option<&Providers>) -> BridgeResult<()> {
        let in_use = match providers {
            Some(providers) => providers.in_use(Kind::Email).await?,
            None => None,
        };
        let Some(in_use) = in_use else {
            self.set(self.seeded());
            return Ok(());
        };
        match open(in_use.provider, &in_use.credentials, self.base().as_deref()) {
            Ok(adapter) => {
                let signs_in_as = match &in_use.provider.connect {
                    Connect::Smtp { username, .. } => placeholders(username)
                        .first()
                        .and_then(|name| in_use.credentials.get(*name))
                        .filter(|user| super::model::address_of(user).is_some())
                        .cloned(),
                    _ => None,
                };
                let account = in_use.account;
                self.set(Some(Current {
                    view: MailInUse {
                        source: MailSource::Provider,
                        provider: in_use.provider.id.clone(),
                        provider_name: in_use.provider.name.clone(),
                        account: Some(account.id.clone()),
                        label: account.label.clone(),
                        summary: adapter.describe(),
                        settings: account.settings.clone(),
                        secrets: account.secrets.clone(),
                    },
                    adapter: Arc::from(adapter),
                    signs_in_as,
                }));
            }
            Err(why) => {
                tracing::warn!(
                    target: "hub", announce = true,
                    "devagotchi hub: the email provider in use, {}, is off: {why}",
                    in_use.provider.name
                );
                self.set(self.seeded());
            }
        }
        Ok(())
    }

    /// Whether the hub can send mail now.
    pub fn available(&self) -> bool {
        self.now().is_some()
    }

    /// The way mail goes out now, as the operator sees it.
    pub fn in_use(&self) -> Option<MailInUse> {
        self.now().map(|current| current.view)
    }

    /// The address mail is sent as, as set (`mail.from`); empty when it is not.
    pub fn from_setting(&self) -> String {
        self.config
            .as_ref()
            .map(|config| config.live().mail_from)
            .unwrap_or_default()
    }

    /// The address mail is sent as: the one set, else the install's, else the address an SMTP
    /// account signs in as.
    pub fn sender(&self) -> Option<Sender> {
        let set = self.from_setting();
        let install = self.seed.as_ref().map(|seed| seed.from.clone());
        let signs_in_as = self.now().and_then(|current| current.signs_in_as);
        [Some(set), install, signs_in_as]
            .into_iter()
            .flatten()
            .find_map(|text| Sender::parse(&text).ok())
    }

    /// The sign-in links one address may be sent in an hour (`mail.per_address_per_hour`).
    pub fn per_address(&self) -> u32 {
        self.config
            .as_ref()
            .map(|config| config.live().mail_per_address)
            .unwrap_or(5)
    }

    /// One plain-text message to `to`, through the way in use, kept in the log.
    pub async fn send(
        &self,
        purpose: Purpose,
        to: &str,
        subject: &str,
        text: &str,
    ) -> Result<Sent, MailError> {
        let current = self.now().ok_or_else(|| {
            MailError::new(
                Failure::NotSetUp,
                "This hub sends no mail: choose a provider in Cloud Admin › Settings › Email.",
            )
        })?;
        let sender = self.sender().ok_or_else(|| {
            MailError::new(
                Failure::NotSetUp,
                "No address to send mail as: set it in Cloud Admin › Settings › Email.",
            )
        })?;
        let message = Outgoing::plain(&sender, to, subject, text)?;
        let sent = current.adapter.send(&message).await.map_err(|mut refusal| {
            refusal.message = message.unnamed(&refusal.message);
            refusal
        });
        self.record(purpose, &current.view.provider_name, &message.to[0], &sent)
            .await;
        sent
    }

    /// Connect, set up TLS and sign in to the way in use, sending nothing (an API's key is proven
    /// when it is connected).
    pub async fn check(&self) -> Result<String, MailError> {
        let current = self
            .now()
            .ok_or_else(|| MailError::new(Failure::NotSetUp, "This hub sends no mail."))?;
        let sender = self.sender().ok_or_else(|| {
            MailError::new(Failure::NotSetUp, "No address to send mail as is set.")
        })?;
        current.adapter.check(&sender).await?;
        Ok(current.view.summary)
    }

    /// Keep a send, and the last one's outcome for `/healthz`. A store that fails is logged: the
    /// send happened either way.
    async fn record(
        &self,
        purpose: Purpose,
        provider: &str,
        to: &str,
        sent: &Result<Sent, MailError>,
    ) {
        let now = crate::engine::system::now_secs();
        *self.last.lock().unwrap_or_else(|p| p.into_inner()) =
            Some((now, sent.as_ref().err().cloned()));
        let Some(store) = &self.store else {
            return;
        };
        let row = store::Row {
            at: secs(now),
            purpose: purpose.code().into(),
            provider: provider.chars().take(80).collect(),
            recipient: masked(to),
            ok: sent.is_ok(),
            failure: sent.as_ref().err().map(|error| error.failure.code().into()),
            message: sent
                .as_ref()
                .err()
                .map(|error| error.message.chars().take(600).collect()),
        };
        let kept = transaction!(store, |connection| {
            Ok(store::insert(connection, &row, super::model::KEPT).await?)
        });
        if let Err(error) = kept {
            tracing::error!(target: "hub", "the mail log: {}", error.message);
        }
    }

    /// The last sends, newest first, and how many went out and failed in the last 24 hours.
    pub async fn log(&self) -> BridgeResult<(Vec<MailSendRow>, u32, u32)> {
        let Some(store) = &self.store else {
            return Ok((Vec::new(), 0, 0));
        };
        let since = secs(crate::engine::system::now_secs().saturating_sub(86_400));
        let (rows, (sent, failed)) = transaction!(store, |connection| {
            let rows = store::recent(connection, super::model::SHOWN as u64).await?;
            let counts = store::counts(connection, since).await?;
            Ok((rows, counts))
        })?;
        let rows = rows
            .into_iter()
            .filter_map(|row| {
                Some(MailSendRow {
                    at: unsecs(row.at),
                    purpose: Purpose::parse(&row.purpose)?,
                    provider: row.provider,
                    to: row.recipient,
                    ok: row.ok,
                    failure: row.failure.as_deref().and_then(Failure::parse),
                    message: row.message,
                })
            })
            .collect();
        let count = |n: i64| u32::try_from(n).unwrap_or(u32::MAX);
        Ok((rows, count(sent), count(failed)))
    }

    /// `/healthz` `mail`: whether the hub sends mail, how, and how the last send went: never a
    /// server, a user, a key or an address.
    pub fn status(&self) -> serde_json::Value {
        let Some(current) = self.now() else {
            return serde_json::json!({ "configured": false });
        };
        let last = self.last.lock().unwrap_or_else(|p| p.into_inner()).clone();
        serde_json::json!({
            "configured": true,
            "source": match current.view.source {
                MailSource::Provider => "provider",
                MailSource::Install => "install",
            },
            "provider": current.view.provider,
            "per_address_per_hour": self.per_address(),
            "last_send": last.map(|(at, error)| serde_json::json!({
                "ok": error.is_none(),
                "at": crate::ui::web::pages::utc(at),
                "error": error.map(|error| error.failure.code()),
            })),
        })
    }
}
