//! The services in the catalog, as data: where each one's API is, how it takes its key, the
//! call that proves a key works, and where a person makes one.

/// How a service takes its key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Auth {
    /// `Authorization: Bearer <key>`.
    Bearer,
    /// `Authorization: <key>`, as Linear takes a personal key.
    Raw,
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

/// The services, in the order the page offers them. Keys first; OAuth connections for the
/// services that need a person's own account come later (plan X7).
pub const CATALOG: [Service; 11] = [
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
    Service {
        id: "stripe",
        title: "Stripe (payments)",
        base: "https://api.stripe.com",
        auth: Auth::Bearer,
        headers: &[],
        check: ("GET", "/v1/balance", None),
        limited: None,
        keys_at: "https://dashboard.stripe.com/apikeys",
        key_hint: "sk_test_… or rk_… (a restricted key)",
    },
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
    Service {
        id: "vercel",
        title: "Vercel",
        base: "https://api.vercel.com",
        auth: Auth::Bearer,
        headers: &[],
        check: ("GET", "/v2/user", None),
        limited: None,
        keys_at: "https://vercel.com/account/settings/tokens",
        key_hint: "a Vercel access token",
    },
    Service {
        id: "supabase",
        title: "Supabase (management)",
        base: "https://api.supabase.com",
        auth: Auth::Bearer,
        headers: &[],
        check: ("GET", "/v1/projects", None),
        limited: None,
        keys_at: "https://supabase.com/dashboard/account/tokens",
        key_hint: "sbp_…",
    },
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
    Service {
        id: "openai",
        title: "OpenAI",
        base: "https://api.openai.com",
        auth: Auth::Bearer,
        headers: &[],
        check: ("GET", "/v1/models", None),
        limited: None,
        keys_at: "https://platform.openai.com/api-keys",
        key_hint: "sk-…",
    },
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
];
