//! The services in the catalog, as data: where each one's API is, how it takes its key, the
//! call that proves a key works, and where a person makes one. Each entry names the service's
//! own API documentation it was checked against (2026-12-03).
//!
//! Only services with one fixed origin and one key are here. Left out on purpose: Datadog (a
//! customer's site picks its host), Discord (its paths carry `@me`, which a call's path may not,
//! and it asks for a User-Agent of its own), Twilio (an account id and a token), Telegram (the
//! token goes in the path), Jira, Shopify and a Supabase project's own API (a host per
//! customer), and every service that needs a person's own account through OAuth (plan X7b).

/// How a service takes its key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Auth {
    /// `Authorization: Bearer <key>`.
    Bearer,
    /// `Authorization: <key>`, as Linear takes a personal key.
    Raw,
    /// `Authorization: <prefix><key>`, as PagerDuty takes `Token token=<key>`.
    Prefixed(&'static str),
    /// A header of the service's own, `<name>: <key>`.
    Header(&'static str),
}

/// One service a connection can be made to.
#[derive(Debug, Clone, Copy)]
pub struct Service {
    /// Its name in the catalog, and the default name of a connection to it.
    pub id: &'static str,
    pub title: &'static str,
    /// Its API's origin; every call goes here and nowhere else.
    pub base: &'static str,
    pub auth: Auth,
    /// Headers every call to it carries (an API version, an Accept, a User-Agent).
    pub headers: &'static [(&'static str, &'static str)],
    /// The call that proves a key works: method, path, and a JSON body when it takes one.
    pub check: (&'static str, &'static str, Option<&'static str>),
    /// An answer to the check that proves the key too, though the call was refused: a key
    /// limited to part of the API, by its status and a word its body carries.
    pub limited: Option<(u16, &'static str)>,
    /// Where a person makes the key.
    pub keys_at: &'static str,
    /// What its keys look like, to guide the person.
    pub key_hint: &'static str,
}

/// The methods a call may use.
pub const METHODS: [&str; 5] = ["GET", "POST", "PUT", "PATCH", "DELETE"];

/// A service whose key is a bearer token and whose calls need no header of their own.
const fn bearer(
    id: &'static str,
    title: &'static str,
    base: &'static str,
    check: &'static str,
    keys_at: &'static str,
    key_hint: &'static str,
) -> Service {
    Service {
        id,
        title,
        base,
        auth: Auth::Bearer,
        headers: &[],
        check: ("GET", check, None),
        limited: None,
        keys_at,
        key_hint,
    }
}

/// The services, in the order the page offers them: email, payments, code and deploys, work,
/// then AI. Keys only; OAuth connections for a person's own account are plan X7b.
pub const CATALOG: [Service; 27] = [
    // https://resend.com/docs/api-reference/domains/list-domains
    Service {
        id: "resend",
        title: "Resend (email)",
        base: "https://api.resend.com",
        auth: Auth::Bearer,
        headers: &[],
        check: ("GET", "/domains", None),
        // A sending-only key, the one an app should hold, answers the check 401
        // `restricted_api_key` (https://resend.com/docs/api-reference/errors).
        limited: Some((401, "restricted_api_key")),
        keys_at: "https://resend.com/api-keys",
        key_hint: "re_…",
    },
    // https://postmarkapp.com/developer/api/server-api
    Service {
        id: "postmark",
        title: "Postmark (email)",
        base: "https://api.postmarkapp.com",
        auth: Auth::Header("x-postmark-server-token"),
        headers: &[("accept", "application/json")],
        check: ("GET", "/server", None),
        limited: None,
        keys_at: "https://account.postmarkapp.com/servers",
        key_hint: "a server API token",
    },
    // https://www.twilio.com/docs/sendgrid/api-reference/how-to-use-the-sendgrid-v3-api/authentication
    // https://www.twilio.com/docs/sendgrid/api-reference/api-key-permissions/retrieve-a-list-of-scopes-for-which-this-user-has-access
    bearer(
        "sendgrid",
        "SendGrid (email)",
        "https://api.sendgrid.com",
        "/v3/scopes",
        "https://app.sendgrid.com/settings/api_keys",
        "a SendGrid API key",
    ),
    // https://docs.stripe.com/api/balance/balance_retrieve
    bearer(
        "stripe",
        "Stripe (payments)",
        "https://api.stripe.com",
        "/v1/balance",
        "https://dashboard.stripe.com/apikeys",
        "sk_test_… or rk_… (a restricted key)",
    ),
    // https://docs.github.com/en/rest/users/users#get-the-authenticated-user
    Service {
        id: "github",
        title: "GitHub",
        base: "https://api.github.com",
        auth: Auth::Bearer,
        headers: &[
            ("accept", "application/vnd.github+json"),
            ("x-github-api-version", "2022-11-28"),
        ],
        check: ("GET", "/user", None),
        limited: None,
        keys_at: "https://github.com/settings/personal-access-tokens",
        key_hint: "github_pat_… (fine-grained)",
    },
    // https://docs.gitlab.com/api/rest/authentication/, https://docs.gitlab.com/api/users/
    Service {
        id: "gitlab",
        title: "GitLab (gitlab.com)",
        base: "https://gitlab.com",
        auth: Auth::Header("private-token"),
        headers: &[],
        check: ("GET", "/api/v4/user", None),
        limited: None,
        keys_at: "https://gitlab.com/-/user_settings/personal_access_tokens",
        key_hint: "glpat-… (read_user at least)",
    },
    // https://vercel.com/docs/rest-api/reference/endpoints/user/get-the-user
    bearer(
        "vercel",
        "Vercel",
        "https://api.vercel.com",
        "/v2/user",
        "https://vercel.com/account/settings/tokens",
        "a Vercel access token",
    ),
    // https://supabase.com/docs/reference/api/introduction
    bearer(
        "supabase",
        "Supabase (management)",
        "https://api.supabase.com",
        "/v1/projects",
        "https://supabase.com/dashboard/account/tokens",
        "sbp_…",
    ),
    // https://developers.cloudflare.com/api/resources/user/subresources/tokens/methods/verify/
    bearer(
        "cloudflare",
        "Cloudflare",
        "https://api.cloudflare.com",
        "/client/v4/user/tokens/verify",
        "https://dash.cloudflare.com/profile/api-tokens",
        "a user API token (not the Global API Key)",
    ),
    // https://docs.npmjs.com/cli/v11/commands/npm-whoami,
    // https://github.com/npm/registry/blob/main/docs/user/authentication.md
    bearer(
        "npm",
        "npm (registry)",
        "https://registry.npmjs.org",
        "/-/whoami",
        "https://docs.npmjs.com/creating-and-viewing-access-tokens",
        "an npm access token",
    ),
    // https://docs.sentry.io/api/auth/, https://docs.sentry.io/api/organizations/list-your-organizations/
    bearer(
        "sentry",
        "Sentry (sentry.io)",
        "https://sentry.io",
        "/api/0/organizations/",
        "https://docs.sentry.io/api/auth/",
        "sntryu_… (org:read at least)",
    ),
    // https://docs.slack.dev/reference/methods/auth.test
    Service {
        id: "slack",
        title: "Slack",
        base: "https://slack.com",
        auth: Auth::Bearer,
        headers: &[],
        check: ("POST", "/api/auth.test", None),
        limited: None,
        keys_at: "https://api.slack.com/apps",
        key_hint: "xoxb-… (a bot token)",
    },
    // https://linear.app/developers/graphql
    Service {
        id: "linear",
        title: "Linear",
        base: "https://api.linear.app",
        auth: Auth::Raw,
        headers: &[],
        check: ("POST", "/graphql", Some(r#"{"query":"{ viewer { id } }"}"#)),
        limited: None,
        keys_at: "https://linear.app/settings/account/security",
        key_hint: "lin_api_…",
    },
    // https://developers.notion.com/reference/get-self, https://developers.notion.com/reference/versioning
    Service {
        id: "notion",
        title: "Notion",
        base: "https://api.notion.com",
        auth: Auth::Bearer,
        headers: &[("notion-version", "2022-06-28")],
        check: ("GET", "/v1/users/me", None),
        limited: None,
        keys_at: "https://www.notion.so/profile/integrations",
        key_hint: "ntn_… (an internal integration secret)",
    },
    // https://docs.pagerduty.com/developer/authentication,
    // https://docs.pagerduty.com/developer/api/reference/rest/abilities/list-abilities
    Service {
        id: "pagerduty",
        title: "PagerDuty",
        base: "https://api.pagerduty.com",
        auth: Auth::Prefixed("Token token="),
        headers: &[],
        check: ("GET", "/abilities", None),
        limited: None,
        keys_at: "https://docs.pagerduty.com/developer/authentication",
        key_hint: "a REST API key",
    },
    // https://developers.openai.com/api/reference/resources/models/methods/list
    bearer(
        "openai",
        "OpenAI",
        "https://api.openai.com",
        "/v1/models",
        "https://platform.openai.com/api-keys",
        "sk-…",
    ),
    // https://platform.claude.com/docs/en/api/models-list, https://platform.claude.com/docs/en/api/versioning
    Service {
        id: "anthropic",
        title: "Anthropic",
        base: "https://api.anthropic.com",
        auth: Auth::Header("x-api-key"),
        headers: &[("anthropic-version", "2023-06-01")],
        check: ("GET", "/v1/models", None),
        limited: None,
        keys_at: "https://console.anthropic.com/settings/keys",
        key_hint: "sk-ant-…",
    },
    // https://aistudio.google.com/api-reference/models, https://aistudio.google.com/docs/api-key
    Service {
        id: "gemini",
        title: "Google Gemini",
        base: "https://generativelanguage.googleapis.com",
        auth: Auth::Header("x-goog-api-key"),
        headers: &[],
        check: ("GET", "/v1beta/models", None),
        limited: None,
        keys_at: "https://aistudio.google.com/apikey",
        key_hint: "a Gemini API key",
    },
    // https://docs.mistral.ai/api/endpoint/models
    bearer(
        "mistral",
        "Mistral AI",
        "https://api.mistral.ai",
        "/v1/models",
        "https://console.mistral.ai/api-keys",
        "a Mistral API key",
    ),
    // https://docs.cohere.com/reference/list-models
    bearer(
        "cohere",
        "Cohere",
        "https://api.cohere.com",
        "/v1/models",
        "https://dashboard.cohere.com/api-keys",
        "a Cohere API key",
    ),
    // https://console.groq.com/docs/api-reference
    bearer(
        "groq",
        "Groq",
        "https://api.groq.com",
        "/openai/v1/models",
        "https://console.groq.com/keys",
        "a Groq API key",
    ),
    // https://openrouter.ai/docs/api-reference/api-keys/get-current-key
    bearer(
        "openrouter",
        "OpenRouter",
        "https://openrouter.ai",
        "/api/v1/key",
        "https://openrouter.ai/keys",
        "sk-or-v1-…",
    ),
    // https://api-docs.deepseek.com/api/list-models
    bearer(
        "deepseek",
        "DeepSeek",
        "https://api.deepseek.com",
        "/models",
        "https://platform.deepseek.com/api_keys",
        "a DeepSeek API key",
    ),
    // https://docs.grok.com/docs/api-reference (docs.x.ai moved there)
    bearer(
        "xai",
        "xAI (Grok)",
        "https://api.x.ai",
        "/v1/api-key",
        "https://console.x.ai/team/default/api-keys",
        "xai-…",
    ),
    // https://docs.together.ai/reference/whoami.md
    bearer(
        "together",
        "Together AI",
        "https://api.together.ai",
        "/v3/whoami",
        "https://api.together.ai/settings/projects/~current/api-keys",
        "a Together project API key",
    ),
    // https://docs.fireworks.ai/api-reference/list-accounts.md
    bearer(
        "fireworks",
        "Fireworks AI",
        "https://api.fireworks.ai",
        "/v1/accounts",
        "https://app.fireworks.ai/settings/users/api-keys",
        "a Fireworks API key",
    ),
    // https://docs.perplexity.ai/api-reference/batches-list-get.md: it takes the bearer key;
    // `GET /v1/models` needs none, so it cannot prove one.
    bearer(
        "perplexity",
        "Perplexity",
        "https://api.perplexity.ai",
        "/v1/batches",
        "https://console.perplexity.ai/project/keys",
        "pplx-…",
    ),
];
