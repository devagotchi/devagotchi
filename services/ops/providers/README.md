# devagotchi-providers

The services a Devagotchi deployment runs on, as data: one catalog per kind (`dns`, `email`,
`sms`, `sign-in`, `payments`, `telemetry`), one JSON file per provider in
`catalog/<kind>/<id>.json`, and the schema generated from the types
(`platform/contracts/schemas/provider.v1.schema.json`). The hub's API and MCP tools, Cloud Admin's Providers screen,
the public site and the CLI read this crate, so a provider is added in one file
(`.ai/ops/plans/platform-foundations.md`, D1).

Add a provider: write its file from the vendor's own pages (with the pages and the date in
`verification`, and what they do not confirm in `gaps`; the pages the operator opens in `links`,
each with the page that documents it), add its line to `src/catalog.rs`, and run
`cargo test -p devagotchi-providers`.

## Email

`catalog/email/` is every way the hub sends its mail (`apps/hub/src/clients/notify/mail/`; the facts
in `.ai/ops/research/2026-12-23-mail-providers.md`):

- **Mailbox presets over SMTP** (`connect.via` `smtp`, a fixed host, `preset: true` in the answer):
  `gmail`, `microsoft-365`, `zoho`, `fastmail`, `icloud`, `proton`, `proton-bridge`.
- **Sending services' APIs** (`via` `api`), each with an adapter in the hub: `postmark`
  (recommended), `resend`, `sendgrid`, `mailgun` and `mailgun-eu`, `amazon-ses`, `brevo`,
  `mailjet`, `sparkpost` and `sparkpost-eu`.
- **Any other server**: `smtp`, whose host, port, security (`choices`, with a `default`), login and
  an optional certificate to trust are the operator's.

Every email entry carries:

- `credentials`: each field the operator types, `secret` ones sealed and only ever shown as a
  hint, typed on Cloud Admin › Settings › Email (or › Providers), never in a chat;
- `links`: `sign-up` (where an account is made; none for `smtp`), `create` (where the key, app
  password, token or SMTP login is made, as deep as the vendor's own docs allow) and `docs` (the
  vendor's own guide); some add one of their own (`microsoft-365#change`, its January 2027 notice);
- `domain_records`: what the sending domain publishes (`spf` as the mechanism its one SPF record
  includes, `dkim`, `dmarc`, `return-path`, `verification`), `{domain}` standing for the sending
  domain; a value of `null`, or a `*` label in a name, is the vendor's to give for each account,
  with a `note` saying where to copy it;
- `requirements`, `pricing` and `verification` as every entry does.

### What the setup runbook reads

`deploy/setup.json` names an email entry's pages as `catalog:email/<id>#<link-id>`, never by URL:
`catalog:email/{mail_provider}#create` for the step that gets the credentials,
`catalog:email/smtp#create` for a mail account typed at install. The operator types them on
**Cloud Admin › Settings › Email** (`/cloud/settings/email`): it proves them, puts them in use,
sends a test and checks the domain's records.
