//! The catalog's types: one provider of one kind, what it needs from the operator, how the hub
//! reaches it, and how far each fact has been proven. The JSON Schema every catalog file follows
//! is generated from these (`schemas/provider.v1.schema.json`).

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What a provider is for: the catalog it is listed in.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// Answers a domain's DNS, so the product's hosts and certificates can be set up.
    Dns,
    /// Sends the product's email: sign-in links, password resets, receipts, alerts.
    Email,
    /// Sends text messages: sign-in codes and alerts.
    Sms,
    /// Signs people in with an account they already have.
    SignIn,
    /// Takes payments: plans and one-time purchases.
    Payments,
    /// Receives the service's traces, metrics and logs.
    Telemetry,
}

impl Kind {
    /// Every kind, in the order Cloud Admin shows their tabs.
    pub const ALL: [Kind; 6] = [
        Kind::Dns,
        Kind::Email,
        Kind::Sms,
        Kind::SignIn,
        Kind::Payments,
        Kind::Telemetry,
    ];

    /// The folder its entries live in, and its name on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Dns => "dns",
            Kind::Email => "email",
            Kind::Sms => "sms",
            Kind::SignIn => "sign-in",
            Kind::Payments => "payments",
            Kind::Telemetry => "telemetry",
        }
    }

    pub fn parse(text: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|kind| kind.as_str() == text)
    }

    /// Its name for a person.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Dns => "Domains & DNS",
            Kind::Email => "Email delivery",
            Kind::Sms => "Text messages",
            Kind::SignIn => "Sign-in",
            Kind::Payments => "Payments",
            Kind::Telemetry => "Telemetry",
        }
    }
}

/// One thing the operator gives the hub to use a provider: an API token, an account id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct Credential {
    /// `[a-z0-9_]`: how the entry's templates name it (`{api_token}`).
    pub id: String,
    pub label: String,
    /// Sealed in the hub's vault and never shown again; only a hint (its last characters) is.
    pub secret: bool,
    /// The provider works without it.
    #[serde(default)]
    pub optional: bool,
    /// What it looks like or which permission it needs, as the vendor says.
    #[serde(default)]
    pub hint: Option<String>,
    /// The values it may take, when it is one of a few (a custom mail server's port and
    /// security, a vendor's regional host): the operator picks one; none, it is typed.
    #[serde(default)]
    pub choices: Vec<String>,
    /// Its value when the operator gives none (one of `choices`, when it has them).
    #[serde(default)]
    pub default: Option<String>,
}

/// Where and how the operator gets the credentials.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct Guide {
    /// The vendor's page where they are made.
    pub url: String,
    /// What to do there, in order.
    pub steps: Vec<String>,
}

/// A page of the vendor's that the operator opens, keyed in [`Provider::links`] by what it is
/// for: `create` (where the credential is made, pre-filled where the vendor documents how),
/// `read` (for an entry with no vendor of its own: what to set up on the operator's own service),
/// or a purpose of the entry's own (`registry-token`, `webhook`). The setup plan names one as
/// `catalog:<kind>/<id>#<link-id>` (`deploy/setup.json`), never by its URL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct Link {
    /// `https://`, on a host the entry names already (its website, its credentials page or its
    /// documentation). `{domain}`, the service's domain, is the one placeholder it may hold.
    pub url: String,
    /// What the operator does there, in one line.
    pub label: String,
    /// The vendor's page that documents this URL, or the steps that reach it (then `label` gives
    /// them, and the entry's `verification.gaps` says so), and each query parameter in `params`.
    pub docs: String,
    /// The day `docs` was read, `YYYY-MM-DD`.
    pub read: String,
    /// Every query parameter `url` sets, each as `docs` documents it; none is invented.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub params: Vec<String>,
}

/// A header (or query parameter) whose value is a template of the entry's credentials:
/// `Bearer {api_token}`, `{prefix}.{secret}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct Field {
    pub name: String,
    pub value: String,
}

/// How a call to the provider's API carries the credentials.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Auth {
    /// `Authorization: Bearer <credential>`.
    Bearer { credential: String },
    /// Headers of the provider's own.
    Headers { headers: Vec<Field> },
    /// HTTP Basic, each part a template.
    Basic { username: String, password: String },
    /// Query parameters on every call.
    Query { params: Vec<Field> },
    /// Fields of every call's JSON body.
    Body { fields: Vec<Field> },
    /// AWS Signature Version 4: the access key, its secret, the region (each a template) and the
    /// AWS service the calls are signed for.
    AwsSigv4 {
        access_key: String,
        secret_key: String,
        region: String,
        service: String,
    },
    /// An OAuth 2.0 access token asked of the vendor's token endpoint first, then sent as a
    /// bearer token until it expires (RFC 6749 §5.1 `access_token`, `expires_in`): the
    /// endpoint's origin (the one other origin a call goes to) and its path (a template where it
    /// is per account), and the grant.
    Oauth2Token {
        token_base: String,
        token_path: String,
        grant: Grant,
    },
}

/// How a token is asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Grant {
    /// RFC 6749 §4.4: the client's id and secret (each a template) for the scope.
    ClientCredentials {
        client_id: String,
        client_secret: String,
        scope: String,
    },
    /// RFC 7523 §2.1: a JWT signed RS256 with a service account's key, the key file's JSON (a
    /// template naming the credential that holds it: its `client_email` the issuer, its
    /// `private_key` the signer, the token endpoint the audience), for the scope.
    JwtBearer { key: String, scope: String },
}

/// The call that proves the credentials work. Its path may name credentials (`{account_sid}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Check {
    pub method: String,
    pub path: String,
    /// A JSON body, for a check that is a POST.
    #[serde(default)]
    pub body: Option<String>,
    /// A form body (`application/x-www-form-urlencoded`), for a check that is a POST.
    #[serde(default)]
    pub form: Option<String>,
    /// Text the answer must hold beside a 2xx status, for an API that answers 200 to a refusal.
    #[serde(default)]
    pub expect: Option<String>,
    /// The refusal that still proves the credentials: a key limited to what the hub needs (only
    /// sending) answered by a read it may not make, in the vendor's documented words.
    #[serde(default)]
    pub limited: Option<Limited>,
}

/// A vendor's answer to a key it knows that may not make the check's call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Limited {
    pub status: u16,
    /// Text the answer holds; empty: any answer of that status.
    #[serde(default)]
    pub says: String,
}

/// How an SMTP connection is secured.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "kebab-case")]
pub enum Tls {
    /// Plain, then STARTTLS (port 587, RFC 6409; STARTTLS required, never skipped).
    Starttls,
    /// TLS from the first byte (port 465, RFC 8314).
    Implicit,
    /// No TLS at all: only to this machine's own loopback (a local relay or bridge, a test's
    /// server); the hub refuses it for any other host.
    None,
}

impl Tls {
    /// Its name in a template's value and on the wire.
    pub fn parse(text: &str) -> Option<Tls> {
        match text.trim() {
            "starttls" => Some(Tls::Starttls),
            "implicit" => Some(Tls::Implicit),
            "none" => Some(Tls::None),
            _ => None,
        }
    }
}

/// An SMTP entry's port: fixed (a preset's), or a template of the credential that gives it
/// (a custom server's, `{port}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Port {
    Fixed(u16),
    From(String),
}

/// An SMTP entry's security: fixed (a preset's), or a template of the credential that gives it
/// (a custom server's, `{security}`), whose value is one of [`Tls`]'s names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Security {
    Fixed(Tls),
    From(String),
}

/// What a DNS record a sending domain publishes is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "kebab-case")]
pub enum RecordPurpose {
    /// SPF (RFC 7208): which servers may send as the domain. The domain has one SPF record; an
    /// entry gives the mechanism it adds to it (`include:spf.mtasv.net`).
    Spf,
    /// DKIM (RFC 6376): the key receivers check each message's signature against.
    Dkim,
    /// DMARC (RFC 7489): what receivers do with mail that fails SPF and DKIM, and where they
    /// report it.
    Dmarc,
    /// The return path (bounce or MAIL FROM domain): where bounces go, aligned with the domain.
    ReturnPath,
    /// A record the vendor checks to prove the domain is the account's.
    Verification,
}

/// A DNS record's type, as a mail vendor asks for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub enum RecordType {
    #[serde(rename = "TXT")]
    Txt,
    #[serde(rename = "CNAME")]
    Cname,
    #[serde(rename = "MX")]
    Mx,
}

impl RecordType {
    pub fn as_str(self) -> &'static str {
        match self {
            RecordType::Txt => "TXT",
            RecordType::Cname => "CNAME",
            RecordType::Mx => "MX",
        }
    }
}

/// A DNS record the domain mail is sent from publishes for this provider's mail to be delivered
/// and pass SPF, DKIM and DMARC, as the vendor's own pages ask for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct DomainRecord {
    pub purpose: RecordPurpose,
    #[serde(rename = "type")]
    pub record_type: RecordType,
    /// Its name, `{domain}` standing for the sending domain (`pm-bounces.{domain}`,
    /// `_dmarc.{domain}`). A label the vendor makes for each account is `*`
    /// (`*._domainkey.{domain}`): the vendor's dashboard gives it.
    pub name: String,
    /// What it holds, `{domain}` and the entry's credentials as templates (`{region}`); for
    /// SPF, the mechanism the domain's one SPF record includes. None: the vendor's dashboard
    /// gives it for each account.
    #[serde(default)]
    pub value: Option<String>,
    /// An MX record's preference.
    #[serde(default)]
    pub priority: Option<u16>,
    /// What the operator does about it, in the vendor's words: where a value is found, when it
    /// is needed.
    #[serde(default)]
    pub note: Option<String>,
}

impl DomainRecord {
    /// Whether the vendor makes its name or its value for each account, so only its dashboard
    /// gives it.
    pub fn per_account(&self) -> bool {
        self.value.is_none() || self.name.split('.').any(|label| label == "*")
    }
}

/// How the hub reaches the provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "via", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Connect {
    /// An HTTP API: its origin (every call goes there and nowhere else; a template where it is
    /// per region or per account), how the credentials go with a call, and the call that proves
    /// them.
    Api {
        base: String,
        auth: Auth,
        check: Check,
    },
    /// SMTP submission, its host, username and password templates of the credentials (a
    /// username or password naming an optional credential the operator left out: no AUTH), its
    /// port and security fixed or a credential's.
    Smtp {
        host: String,
        port: Port,
        tls: Security,
        username: String,
        password: String,
        /// A template of the credential holding the one certificate (PEM) the server's must
        /// chain to, in place of the platform's roots: a local bridge's own, a private CA's.
        /// Left empty by the operator, the platform's roots are used.
        #[serde(default)]
        certificate: Option<String>,
    },
    /// OpenID Connect: the issuer (its discovery document at
    /// `<issuer>/.well-known/openid-configuration`), a template where it is per customer, and
    /// the scopes asked for.
    Oidc { issuer: String, scopes: Vec<String> },
    /// OAuth 2.0 sign-in that is not OpenID Connect: its endpoints and scopes.
    Oauth2 {
        authorize_url: String,
        token_url: String,
        userinfo_url: String,
        scopes: Vec<String>,
    },
    /// OTLP export over HTTP: the endpoint (a template where it is per account), and how the
    /// credentials go with each export; none for a collector of the operator's own.
    Otlp {
        endpoint: String,
        #[serde(default)]
        auth: Option<Auth>,
    },
}

/// How far an entry has been proven.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "lowercase")]
pub enum Proof {
    /// Read from the vendor's documentation.
    Docs,
    /// A real account connected in this repository's tests.
    Ci,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Verification {
    pub level: Proof,
    /// `YYYY-MM-DD`.
    pub on: String,
    /// The vendor's pages this was read from.
    pub docs: Vec<String>,
    /// The test that proves it, when `level` is `ci`.
    #[serde(default)]
    pub test: Option<String>,
    /// What the documentation did not confirm.
    #[serde(default)]
    pub gaps: Option<String>,
}

/// One provider of one kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Provider {
    pub schema: String,
    /// `[a-z0-9-]`, the file's name, unique in its kind.
    pub id: String,
    /// The folder it lives in.
    pub kind: Kind,
    pub name: String,
    /// `[a-z0-9-]`: the company, the same in each kind it has an entry in.
    pub vendor: String,
    /// What it does for the operator, in one sentence.
    pub summary: String,
    /// The catalog's first choice for its kind: exactly one per kind.
    #[serde(default)]
    pub recommended: bool,
    pub website: String,
    /// What it costs, as the vendor says, when it says.
    #[serde(default)]
    pub pricing: Option<String>,
    /// What an account needs before the API works (a number of domains, a registration).
    #[serde(default)]
    pub requirements: Option<String>,
    pub credentials: Vec<Credential>,
    pub get_credentials: Guide,
    /// The vendor's pages the operator opens, by link id ([`Link`]).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub links: BTreeMap<String, Link>,
    pub connect: Connect,
    /// For DNS: nameserver host patterns that say a domain's DNS is answered here
    /// (`*.ns.cloudflare.com`), so the panel names the provider from a lookup.
    #[serde(default)]
    pub nameservers: Vec<String>,
    /// For email: the records the sending domain publishes for this provider's mail (SPF, DKIM,
    /// DMARC, the return path), which the hub checks in DNS and can set through the DNS provider.
    #[serde(default)]
    pub domain_records: Vec<DomainRecord>,
    pub verification: Verification,
}

/// How the hub reaches a provider, as an answer shows it: the way only, never a template.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "kebab-case")]
pub enum Via {
    Api,
    Smtp,
    Oidc,
    Oauth2,
    Otlp,
}

/// One provider as the API and the UI show it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ProviderEntry {
    pub id: String,
    pub kind: Kind,
    pub name: String,
    pub vendor: String,
    pub summary: String,
    pub recommended: bool,
    pub website: String,
    pub pricing: Option<String>,
    pub requirements: Option<String>,
    pub credentials: Vec<Credential>,
    pub get_credentials: Guide,
    /// The vendor's pages the operator opens (where an account is made, where the key is made,
    /// its own guide), by link id.
    pub links: BTreeMap<String, Link>,
    pub via: Via,
    /// For an SMTP entry: whether it is a vendor's server (a preset, its host fixed) rather than
    /// one the operator names.
    pub preset: bool,
    pub nameservers: Vec<String>,
    pub domain_records: Vec<DomainRecord>,
    pub proof: Proof,
    pub checked_on: String,
    pub docs: Vec<String>,
    pub gaps: Option<String>,
}

/// One kind's catalog: its recommended provider first, then the rest by name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct KindCatalog {
    pub kind: Kind,
    pub label: String,
    pub providers: Vec<ProviderEntry>,
}

/// `GET /api/v1/providers/catalog`: every kind's catalog, in [`Kind::ALL`]'s order. The UI's
/// types are generated from this one definition (`devtool/api-codegen`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct CatalogAnswer {
    /// [`crate::ANSWER_SCHEMA`].
    pub schema: String,
    pub kinds: Vec<KindCatalog>,
}
