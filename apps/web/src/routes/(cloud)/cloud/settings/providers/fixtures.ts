// Providers as the engine answers them (`providers_list`), for the view's stories and tests: a
// slice of the real catalog (services/ops/providers), and a Cloudflare account in use.
import type { KindCatalog, ProviderAccountView, ProviderEntry, ProvidersAnswer } from "../../../../../api/generated/providers.ts";

// What every entry carries beside its own facts: its proof, and (for these, none) links and records.
const docs = (url: string) => ({
  proof: "docs" as const,
  checked_on: "2026-12-17",
  docs: [url],
  gaps: null,
  links: {},
  preset: false,
  domain_records: [],
});

const cloudflare: ProviderEntry = {
  id: "cloudflare",
  kind: "dns",
  name: "Cloudflare",
  vendor: "cloudflare",
  summary: "Answers your domain's DNS for free; the hub adds and keeps its records with a token limited to that one domain.",
  recommended: true,
  website: "https://www.cloudflare.com",
  pricing: "DNS is included in Cloudflare's Free plan.",
  requirements: "The domain uses Cloudflare's nameservers (it is a zone in your Cloudflare account).",
  credentials: [{ id: "api_token", label: "API token", secret: true, optional: false, hint: "Made from the \"Edit zone DNS\" template, limited to this zone." }],
  get_credentials: {
    url: "https://dash.cloudflare.com/profile/api-tokens",
    steps: ["Open My Profile, then API Tokens, and choose Create Token.", "Use the \"Edit zone DNS\" template.", "Under Zone Resources, include only this domain.", "Create the token and copy it: Cloudflare shows it once."],
  },
  via: "api",
  nameservers: ["*.ns.cloudflare.com"],
  ...docs("https://developers.cloudflare.com/fundamentals/api/get-started/create-token/"),
};

const porkbun: ProviderEntry = {
  ...cloudflare,
  id: "porkbun",
  name: "Porkbun",
  vendor: "porkbun",
  summary: "A registrar whose DNS the hub edits with an API key and secret.",
  recommended: false,
  website: "https://porkbun.com",
  pricing: null,
  requirements: "API access is switched on for each domain, under Domain Management.",
  credentials: [
    { id: "api_key", label: "API key", secret: true, optional: false, hint: "Starts with pk1_." },
    { id: "secret_api_key", label: "Secret API key", secret: true, optional: false, hint: "Starts with sk1_." },
  ],
  get_credentials: { url: "https://porkbun.com/account/api", steps: ["Open Account, then API Access.", "Create an API key and copy both parts."] },
  nameservers: ["*.porkbun.com"],
  ...docs("https://porkbun.com/api/json/v3/documentation"),
};

const postmark: ProviderEntry = {
  ...cloudflare,
  id: "postmark",
  kind: "email",
  name: "Postmark",
  vendor: "postmark",
  summary: "Sends the service's email over SMTP with a server token.",
  pricing: null,
  requirements: "A verified sender signature or domain.",
  credentials: [{ id: "server_token", label: "Server API token", secret: true, optional: false, hint: null }],
  get_credentials: { url: "https://account.postmarkapp.com/servers", steps: ["Open the server, then API Tokens.", "Copy the Server API token."] },
  via: "smtp",
  nameservers: [],
  ...docs("https://postmarkapp.com/developer/user-guide/send-email-with-smtp"),
};

const twilio: ProviderEntry = {
  ...postmark,
  id: "twilio",
  kind: "sms",
  name: "Twilio",
  vendor: "twilio",
  summary: "Sends sign-in codes and alerts as text messages.",
  requirements: "US numbers need A2P 10DLC or toll-free registration before they send.",
  credentials: [
    { id: "account_sid", label: "Account SID", secret: false, optional: false, hint: "Starts with AC." },
    { id: "auth_token", label: "Auth token", secret: true, optional: false, hint: null },
    { id: "from_number", label: "Sender number", secret: false, optional: true, hint: "In E.164 form, +15551234567." },
  ],
  get_credentials: { url: "https://console.twilio.com", steps: ["Under Account Info, copy the Account SID and the Auth Token."] },
  via: "api",
};

const kinds: KindCatalog[] = [
  { kind: "dns", label: "Domains & DNS", providers: [cloudflare, porkbun] },
  { kind: "email", label: "Email delivery", providers: [postmark] },
  { kind: "sms", label: "Text messages", providers: [twilio] },
  { kind: "sign-in", label: "Sign-in", providers: [] },
  { kind: "payments", label: "Payments", providers: [] },
  { kind: "telemetry", label: "Telemetry", providers: [] },
];

export const cloudflareAccount: ProviderAccountView = {
  id: "prv-0123456789abcdef0123456789abcdef",
  kind: "dns",
  provider: "cloudflare",
  provider_name: "Cloudflare",
  label: "Cloudflare",
  settings: {},
  secrets: [{ credential: "api_token", hint: "…4f2a" }],
  in_use: true,
  check: { ok: true, message: "Cloudflare accepted these credentials.", at: 1_797_000_000 },
  created_at: 1_797_000_000,
};

/** An operator's view: the catalog and one account in use. */
export const providersAnswer: ProvidersAnswer = {
  catalog: { schema: "devagotchi.providers-catalog/v1", kinds },
  accounts: [cloudflareAccount],
  may_change: true,
};

/** Nothing connected yet. */
export const freshProviders: ProvidersAnswer = { ...providersAnswer, accounts: [] };

/** Staff: the same, without changing it. */
export const staffProviders: ProvidersAnswer = { ...providersAnswer, may_change: false };
