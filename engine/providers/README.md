# devagotchi-providers

The services a Devagotchi deployment runs on, as data: one catalog per kind (`dns`, `email`,
`sms`, `sign-in`, `payments`, `telemetry`), one JSON file per provider in
`catalog/<kind>/<id>.json`, and the schema generated from the types
(`schemas/provider.v1.schema.json`). The hub's API and MCP tools, Cloud Admin's Providers screen,
the public site and the CLI read this crate, so a provider is added in one file
(`.ai/ops/plans/platform-foundations.md`, D1).

Add a provider: write its file from the vendor's own pages (with the pages and the date in
`verification`, and what they do not confirm in `gaps`; the pages the operator opens in `links`,
each with the page that documents it), add its line to `src/catalog.rs`, and run
`cargo test -p devagotchi-providers`.
