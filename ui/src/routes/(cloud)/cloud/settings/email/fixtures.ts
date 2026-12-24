// Cloud Admin › Settings › Email in each of its states, typed against the generated client: the
// providers as the email catalog has them (a mailbox preset, a sending service's API, any server),
// how mail goes, the last sends, and the domain's records.

import type { MailAnswer, MailRecordsAnswer, ProviderEntry } from "../../../../../api/generated/notify.ts";

const READ = "2026-12-23";

export const gmail: ProviderEntry = {
  id: "gmail",
  kind: "email",
  name: "Google Workspace and Gmail",
  vendor: "google",
  summary: "Sends the service's email from a Google Workspace or Gmail mailbox over SMTP, signed in with an app password.",
  recommended: false,
  website: "https://workspace.google.com",
  pricing: null,
  requirements: "2-Step Verification turned on and an app password. Workspace sends up to 2,000 messages a day through smtp.gmail.com.",
  credentials: [
    { id: "username", label: "Address", secret: false, optional: false, hint: "The mailbox's full address.", choices: [], default: null },
    { id: "app_password", label: "App password", secret: true, optional: false, hint: "The 16-character app password made for this service.", choices: [], default: null },
  ],
  get_credentials: {
    url: "https://myaccount.google.com/apppasswords",
    steps: ["Turn on 2-Step Verification for the account, if it is not on.", "Open myaccount.google.com/apppasswords, name an app password for this service and create it."],
  },
  links: {
    "sign-up": { url: "https://accounts.google.com/signup", label: "Make a Google Account", docs: "https://support.google.com/mail/answer/56256", read: READ },
    create: { url: "https://myaccount.google.com/apppasswords", label: "Create an app password for this service", docs: "https://support.google.com/accounts/answer/185833", read: READ },
    docs: {
      url: "https://knowledge.workspace.google.com/admin/gmail/send-email-from-a-printer-scanner-or-app",
      label: "Google's guide to sending from an app",
      docs: "https://knowledge.workspace.google.com/admin/gmail/send-email-from-a-printer-scanner-or-app",
      read: READ,
    },
  },
  via: "smtp",
  preset: true,
  nameservers: [],
  domain_records: [],
  proof: "docs",
  checked_on: READ,
  docs: ["https://support.google.com/accounts/answer/185833"],
  gaps: null,
};

export const postmark: ProviderEntry = {
  ...gmail,
  id: "postmark",
  name: "Postmark",
  vendor: "postmark",
  summary: "Sends the service's transactional email through Postmark's Email API with one server API token.",
  recommended: true,
  website: "https://postmarkapp.com",
  pricing: "Free developer plan: 100 emails a month. Basic from $15 a month.",
  requirements: "The From address is a confirmed sender signature or on a verified domain.",
  credentials: [{ id: "server_token", label: "Server API token", secret: true, optional: false, hint: "The server's API token, not the Account API token.", choices: [], default: null }],
  get_credentials: { url: "https://account.postmarkapp.com", steps: ["Open Servers, then the server this service sends from.", "Open its API Tokens tab and copy the Server API token."] },
  links: {
    "sign-up": { url: "https://account.postmarkapp.com/sign_up", label: "Sign up for Postmark", docs: "https://postmarkapp.com/pricing", read: READ },
    create: { url: "https://account.postmarkapp.com", label: "Copy the Server API token", docs: "https://postmarkapp.com/support/article/1008-what-are-the-account-and-server-api-tokens", read: READ },
    docs: { url: "https://postmarkapp.com/developer", label: "Postmark's developer guide", docs: "https://postmarkapp.com/developer", read: READ },
  },
  via: "api",
  preset: false,
  gaps: "No rate limit is stated beyond 429.",
};

export const custom: ProviderEntry = {
  ...gmail,
  id: "smtp",
  name: "Custom SMTP server",
  vendor: "smtp",
  summary: "Sends the service's email through any mail server that takes authenticated submission.",
  website: "https://www.rfc-editor.org/rfc/rfc6409",
  requirements: null,
  credentials: [
    { id: "host", label: "SMTP host", secret: false, optional: false, hint: "The submission host your mail provider names.", choices: [], default: null },
    { id: "port", label: "Port", secret: false, optional: false, hint: "587 for STARTTLS, 465 for TLS.", choices: [], default: "587" },
    { id: "security", label: "Security", secret: false, optional: false, hint: "STARTTLS, TLS, or none: this machine only.", choices: ["starttls", "implicit", "none"], default: "starttls" },
    { id: "username", label: "Username", secret: false, optional: true, hint: "Usually the full address.", choices: [], default: null },
    { id: "password", label: "Password", secret: true, optional: true, hint: "The account's password or app password.", choices: [], default: null },
  ],
  get_credentials: { url: "https://www.rfc-editor.org/rfc/rfc6409", steps: ["Ask your mail provider for the submission host, its port and its security."] },
  links: {
    create: { url: "https://www.rfc-editor.org/rfc/rfc6409", label: "What submission is", docs: "https://www.rfc-editor.org/rfc/rfc6409", read: READ },
    docs: { url: "https://www.rfc-editor.org/rfc/rfc8314", label: "Why TLS on 465 is preferred", docs: "https://www.rfc-editor.org/rfc/rfc8314", read: READ },
  },
  preset: false,
};

const providers = [postmark, gmail, custom];

/** A fresh install: its own server named at install, nothing chosen here, nothing sent. */
export const installed: MailAnswer = {
  can_change: true,
  in_use: {
    source: "install",
    provider: "smtp",
    provider_name: "This server's mail server",
    account: null,
    label: "Set at install",
    summary: "smtp.example.com:587, STARTTLS, signed in as hub@example.com",
    settings: {},
    secrets: [],
  },
  from: "Hub <hub@example.com>",
  providers,
  sends: [],
  sent_today: 0,
  failed_today: 0,
};

/** Nothing sends mail yet. */
export const nothing: MailAnswer = { ...installed, in_use: null, from: "" };

/** Postmark in use, with a day of sends and one failure. */
export const sending: MailAnswer = {
  ...installed,
  in_use: {
    source: "provider",
    provider: "postmark",
    provider_name: "Postmark",
    account: "prv-0123456789abcdef0123456789abcdef",
    label: "Postmark",
    summary: "Postmark's Email API",
    settings: {},
    secrets: [{ credential: "server_token", hint: "…4f2a" }],
  },
  from: "Service <service@example.com>",
  sends: [
    { at: 1797000600, purpose: "password_reset", provider: "Postmark", to: "a…@example.org", ok: true, failure: null, message: null },
    {
      at: 1797000300,
      purpose: "test",
      provider: "Postmark",
      to: "o…@example.net",
      ok: false,
      failure: "sender_refused",
      message: "Postmark refused the address mail is sent as (422: ErrorCode 300 Invalid 'From' address). Send as an address of a confirmed sender signature.",
    },
    { at: 1797000000, purpose: "sign_in_link", provider: "Postmark", to: "g…@example.com", ok: true, failure: null, message: null },
  ],
  sent_today: 3,
  failed_today: 1,
};

/** As staff with service:read only. */
export const staff: MailAnswer = { ...sending, can_change: false };

/** The domain's records for Postmark: DKIM from the dashboard, the return path and DMARC to set. */
export const toSet: MailRecordsAnswer = {
  domain: "example.com",
  provider: "Postmark",
  dns_provider: "Cloudflare",
  can_set: true,
  records: [
    {
      key: "TXT *._domainkey.example.com",
      purpose: "dkim",
      type: "TXT",
      name: "*._domainkey.example.com",
      want: null,
      priority: null,
      found: [],
      state: "at_vendor",
      settable: false,
      note: "Copy the host and value from Sender Signatures › the domain › DNS Settings.",
    },
    {
      key: "CNAME pm-bounces.example.com",
      purpose: "return-path",
      type: "CNAME",
      name: "pm-bounces.example.com",
      want: "pm.mtasv.net",
      priority: null,
      found: [],
      state: "missing",
      settable: true,
      note: "Optional, for DMARC's SPF alignment.",
    },
    {
      key: "TXT _dmarc.example.com",
      purpose: "dmarc",
      type: "TXT",
      name: "_dmarc.example.com",
      want: "v=DMARC1; p=none",
      priority: null,
      found: [],
      state: "missing",
      settable: true,
      note: "Start with p=none.",
    },
  ],
  message: "2 of 3 records for example.com need a change.",
};

/** Every record the hub can check is in place. */
export const inPlace: MailRecordsAnswer = {
  ...toSet,
  records: toSet.records.map((record) =>
    record.settable ? { ...record, state: "right", settable: false, found: [record.want ?? ""] } : record,
  ),
  message: "Every record the hub can check is in place; 1 more is copied from Postmark's dashboard.",
};

/** No DNS provider connected: the records are listed to set by hand. */
export const byHand: MailRecordsAnswer = {
  ...toSet,
  dns_provider: null,
  can_set: false,
  records: toSet.records.map((record) => ({ ...record, settable: false })),
};
