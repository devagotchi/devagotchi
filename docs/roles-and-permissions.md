# Roles and permissions

Generated from the access matrix (`apps/hub/src/identity/authz/matrix/model.rs`), which a person reviews; `authz::tests::proof` holds the running hub to it over HTTP for every caller below and in Postgres (`devagotchi.authz_can`), and fails when this page is not what the code makes. Rewrite it with `DEVAGOTCHI_WRITE_ACCESS_MATRIX=1 cargo test -p devagotchi-hub --lib authz::tests::proof::the_published`. Do not edit it by hand.

The owner holds every permission without a role. A staff member holds roles beside their own account, so they are a customer too. `support:act-as` is defined for support acting as a customer (platform-foundations R5) and held by no role: R5 adds a ticket and a reason, read-only by default, a time limit, the customer told, and every step audited.

## What each built-in role holds

| Area | Permission | What it allows | Admin | Billing | Support | Operations | Read-only |
|---|---|---|---|---|---|---|---|
| The service | `service:read` | See the service's overview: what is set up and how it runs. | yes | yes | yes | yes | yes |
| The service | `service:manage` | Change how the service runs: who may sign up, its addresses, its updates. | yes | no | no | yes | no |
| The service | `settings:manage` | Change the hub's own settings: sign-in, email, measurements. | yes | no | no | yes | no |
| Customers | `customers:read` | See the customers and their accounts. | yes | yes | yes | yes | yes |
| Customers | `customers:manage` | Add a customer, let one in, move one to a plan, comp one for a while, suspend and resume one, send a welcome again, write notes. | yes | no | no | no | no |
| Customers | `invites:manage` | Make and revoke invite codes, and see who signed up with each. | yes | no | no | no | no |
| Plans and billing | `plans:manage` | Change the plans and prices customers choose from. | yes | yes | no | no | no |
| Plans and billing | `billing:read` | See plans, payments, subscriptions and invoices. | yes | yes | no | no | yes |
| Plans and billing | `billing:manage` | Connect payment providers, refund, change a subscription. | yes | yes | no | no | no |
| Providers | `providers:read` | See the providers the service runs on. | yes | no | no | yes | yes |
| Providers | `providers:manage` | Connect, check, choose and disconnect providers. | yes | no | no | yes | no |
| Staff and roles | `staff:read` | See who helps run the service, their roles and what each role allows. | yes | no | yes | no | yes |
| Staff and roles | `staff:manage` | Invite staff, give them roles for good or until a day, take roles away. | yes | no | no | no | no |
| Staff and roles | `roles:manage` | Make, change and delete the service's own roles. | yes | no | no | no | no |
| Measurements and audit | `insights:read` | See the service's measurements: visits, sign-ups, usage. | yes | yes | no | yes | yes |
| Measurements and audit | `audit:read` | Read the record of every change. | yes | no | yes | yes | yes |
| Support | `support:access` | Open a customer's space with their consent, for a time. | yes | no | yes | no | no |
| Support | `support:act-as` | Act as a customer for a ticket and a reason, for a time, as they see. | no | no | no | no | no |
| Support | `requests:read` | See what visitors asked for on the site's Talk to an expert page: their name, email and words. | yes | no | yes | no | yes |
| Support | `requests:answer` | Answer those requests, by email when the hub sends mail, and close them. | yes | no | yes | no | no |
| The site's content | `content:read` | See the site's posts, guides, help and videos, drafts included, and each page's words for search engines. | yes | no | no | no | yes |
| The site's content | `content:manage` | Write, publish, schedule, unpublish and delete the site's posts, guides, help and videos; set each page's search title, description, share picture and indexing, and the search engines' codes. | yes | no | no | no | no |

## Feature flags

Whether something is on, beside who may (ADR 0027): each flag is declared by the domain that owns it (`apps/hub/src/ops/flags/`). A release flag hides unfinished work from the hosted service's customers and fails a test after its last day; an ops flag is a switch the service keeps. Staff with `settings:manage` set rules on top (`flags_set`), each change on the audit chain. The columns say what each answers with no rule set (a switch on or off, a flag of words its word): on the hosted service's own builds (`main`, `release`), on a self-hosted hub, and in a development or CI build.

| Flag | Kind | Last day | What it decides | Hosted | Self-hosted | Development and CI |
|---|---|---|---|---|---|---|
| `connections.on` | ops | — | Connections: outside services people connect for their agents and apps to call. | yes | yes | yes |
| `dns.untried_adapters` | release | 2027-01-31 | Reading and setting DNS records at a provider the hub has not yet been run against (every DNS provider but Cloudflare). | no | yes | yes |
| `notify.push` | release | 2027-01-31 | Phone notifications: turning them on for a device, and a test approval. | no | yes | yes |
| `observe.service` | ops | — | Send the hub's traces, metrics and logs to the telemetry provider in use (diagnostic level 1). | no | no | no |
| `tenancy.own_domains` | release | 2027-01-31 | A space's own domain: adding one, checking its records, setting them through the space's DNS connection. | no | yes | yes |
| `tenancy.sign_up` | ops | — | Who may sign up: nobody, only with an invite, anyone onto the waiting list, or anyone at once. | `invite_only` | `nobody` | `open` |

## Who may call each endpoint

153 endpoints: 15 answer anyone, 53 any signed-in account on its own things, 84 staff by permission, 1 an app's API key alone (no browser session, so every caller below is refused). 12 are behind a feature flag and 0 need an entitlement: whoever may call one is answered the gate's refusal while it is off or not included, and a caller who may not is refused as before, so learns nothing of what is on.

| Endpoint | Method and path | Needs | Flag | Entitlement | Signed out | Customer | Admin | Billing | Support | Operations | Read-only | Owner |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `connectors_list` | `GET /api/v1/connectors` | anyone | — | — | yes | yes | yes | yes | yes | yes | yes | yes |
| `identity_consent_get` | `GET /api/v1/identity/consent` | anyone | — | — | yes | yes | yes | yes | yes | yes | yes | yes |
| `identity_session_get` | `GET /api/v1/identity/session` | anyone | — | — | yes | yes | yes | yes | yes | yes | yes | yes |
| `identity_move_guest_preview` | `GET /api/v1/identity/move-guest` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `identity_move_guest_confirm` | `POST /api/v1/identity/move-guest` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `identity_profile_get` | `GET /api/v1/identity/profile` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `identity_username_check` | `GET /api/v1/identity/username` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `identity_profile_set` | `POST /api/v1/identity/profile` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `identity_security_get` | `GET /api/v1/identity/security` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `identity_session_end` | `POST /api/v1/identity/sessions/end` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `identity_sessions_end_others` | `POST /api/v1/identity/sessions/end-others` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `identity_password_change` | `POST /api/v1/identity/password` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `identity_claim_get` | `GET /api/v1/identity/claim` | anyone | — | — | yes | yes | yes | yes | yes | yes | yes | yes |
| `identity_claim` | `POST /api/v1/identity/claim` | anyone | — | — | yes | yes | yes | yes | yes | yes | yes | yes |
| `identity_claim_mail` | `POST /api/v1/identity/claim/mail` | anyone | — | — | yes | yes | yes | yes | yes | yes | yes | yes |
| `identity_master_make` | `POST /api/v1/identity/master` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `identity_sign_up_get` | `GET /api/v1/identity/sign-up` | anyone | — | — | yes | yes | yes | yes | yes | yes | yes | yes |
| `identity_invite_check` | `POST /api/v1/identity/sign-up/invite` | anyone | — | — | yes | yes | yes | yes | yes | yes | yes | yes |
| `identity_invite_accept` | `POST /api/v1/identity/sign-up/invite/accept` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `identity_sign_up` | `POST /api/v1/identity/sign-up` | anyone | — | — | yes | yes | yes | yes | yes | yes | yes | yes |
| `identity_propagation_get` | `GET /api/v1/identity/propagation` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `identity_propagation_set` | `POST /api/v1/identity/propagation` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `identity_password_reset_get` | `GET /api/v1/identity/password-reset` | anyone | — | — | yes | yes | yes | yes | yes | yes | yes | yes |
| `identity_password_reset_ask` | `POST /api/v1/identity/password-reset/ask` | anyone | — | — | yes | yes | yes | yes | yes | yes | yes | yes |
| `identity_password_reset` | `POST /api/v1/identity/password-reset` | anyone | — | — | yes | yes | yes | yes | yes | yes | yes | yes |
| `identity_welcome_check` | `POST /api/v1/identity/join` | anyone | — | — | yes | yes | yes | yes | yes | yes | yes | yes |
| `identity_welcome_set` | `POST /api/v1/identity/join/password` | anyone | — | — | yes | yes | yes | yes | yes | yes | yes | yes |
| `identity_builtin_get` | `GET /api/v1/identity/builtin` | `service:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `identity_fields_get` | `GET /api/v1/identity/fields` | `service:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `identity_fields_set` | `POST /api/v1/identity/fields` | `settings:manage` | — | — | no | no | yes | no | no | yes | no | yes |
| `identity_apps_list` | `GET /api/v1/identity/apps` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `identity_app_scopes_set` | `POST /api/v1/identity/apps/scopes` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `identity_app_end` | `POST /api/v1/identity/apps/end` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `ops_tokens_get` | `GET /api/v1/ops/tokens` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `ops_tool_lists_get` | `GET /api/v1/ops/tool-lists` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `ops_call_get` | `GET /api/v1/ops/calls/{seq}` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `ops_insights_get` | `GET /api/v1/ops/insights` | `insights:read` | — | — | no | no | yes | yes | no | yes | yes | yes |
| `ops_installs_get` | `GET /api/v1/ops/installs` | `service:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `ops_telemetry_install_reset` | `POST /api/v1/ops/telemetry/install/reset` | `settings:manage` | — | — | no | no | yes | no | no | yes | no | yes |
| `observe_health_get` | `GET /api/v1/observe/health` | `service:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `observe_errors_get` | `GET /api/v1/observe/errors` | `service:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `observe_request_get` | `GET /api/v1/observe/requests/{id}` | `service:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `observe_levels_get` | `GET /api/v1/observe/levels` | `service:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `modules_list` | `GET /api/v1/modules` | `service:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `observe_advanced_set` | `POST /api/v1/observe/advanced` | `support:access` | — | — | no | no | yes | no | yes | no | no | yes |
| `observe_debug_set` | `POST /api/v1/observe/debug` | `service:manage` | — | — | no | no | yes | no | no | yes | no | yes |
| `ops_dev_stats_get` | `GET /api/v1/ops/dev-stats` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `ops_dev_stats_set` | `POST /api/v1/ops/dev-stats` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `ops_diagnostics_export` | `POST /api/v1/ops/diagnostics` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `machines_add` | `POST /api/v1/machines/add` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `machines_ready_get` | `GET /api/v1/machines/{name}/ready` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `machines_list` | `GET /api/v1/machines` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `machines_waiting_get` | `GET /api/v1/machines/waiting` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `machines_approve` | `POST /api/v1/machines/approve` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `connections_list` | `GET /api/v1/connections` | an account | `connections.on` | — | no | yes | yes | yes | yes | yes | yes | yes |
| `connections_add` | `POST /api/v1/connections/add` | an account | `connections.on` | — | no | yes | yes | yes | yes | yes | yes | yes |
| `connections_remove` | `POST /api/v1/connections/remove` | an account | `connections.on` | — | no | yes | yes | yes | yes | yes | yes | yes |
| `connections_call` | `POST /api/v1/connections/call` | an API key | `connections.on` | — | no | no | no | no | no | no | no | no |
| `notify_push_get` | `GET /api/v1/notify/push` | an account | `notify.push` | — | no | yes | yes | yes | yes | yes | yes | yes |
| `notify_push_subscribe` | `POST /api/v1/notify/push/subscribe` | an account | `notify.push` | — | no | yes | yes | yes | yes | yes | yes | yes |
| `notify_push_unsubscribe` | `POST /api/v1/notify/push/unsubscribe` | an account | `notify.push` | — | no | yes | yes | yes | yes | yes | yes | yes |
| `notify_push_test` | `POST /api/v1/notify/push/test` | an account | `notify.push` | — | no | yes | yes | yes | yes | yes | yes | yes |
| `notify_mail_get` | `GET /api/v1/notify/mail` | `service:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `notify_mail_save` | `POST /api/v1/notify/mail` | `settings:manage` | — | — | no | no | yes | no | no | yes | no | yes |
| `notify_mail_test` | `POST /api/v1/notify/mail/test` | `settings:manage` | — | — | no | no | yes | no | no | yes | no | yes |
| `notify_mail_records_get` | `GET /api/v1/notify/mail/records` | `service:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `notify_mail_records_set` | `POST /api/v1/notify/mail/records` | `service:manage` | — | — | no | no | yes | no | no | yes | no | yes |
| `agenticff_boards_list` | `GET /api/v1/agenticff/boards` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `agenticff_board_get` | `GET /api/v1/agenticff/boards/{project}` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `agenticff_ticket_get` | `GET /api/v1/agenticff/boards/{project}/tickets/{id}` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `agenticff_ticket_note` | `POST /api/v1/agenticff/boards/{project}/tickets/{id}/note` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `agenticff_ticket_change` | `POST /api/v1/agenticff/boards/{project}/tickets/{id}/change` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `agenticff_approvals_list` | `GET /api/v1/agenticff/approvals` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `agenticff_approval_decide` | `POST /api/v1/agenticff/approvals/decide` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `agenticff_standing_revoke` | `POST /api/v1/agenticff/approvals/standing/revoke` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `knowledge_list` | `GET /api/v1/knowledge` | anyone | — | — | yes | yes | yes | yes | yes | yes | yes | yes |
| `input_get` | `GET /api/v1/input/{id}` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `input_submit` | `POST /api/v1/input/submit` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `asks_list` | `GET /api/v1/asks` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `feedback_get` | `GET /api/v1/feedback` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `feedback_requests_list` | `GET /api/v1/feedback/requests` | `requests:read` | — | — | no | no | yes | no | yes | no | yes | yes |
| `feedback_request_answer` | `POST /api/v1/feedback/requests/answer` | `requests:answer` | — | — | no | no | yes | no | yes | no | no | yes |
| `feedback_request_close` | `POST /api/v1/feedback/requests/close` | `requests:answer` | — | — | no | no | yes | no | yes | no | no | yes |
| `events_list` | `GET /api/v1/activity` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `tenancy_address_get` | `GET /api/v1/tenancy/address` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `tenancy_username_take` | `POST /api/v1/tenancy/address/username` | an account | — | — | no | yes | yes | yes | yes | yes | yes | yes |
| `tenancy_domain_add` | `POST /api/v1/tenancy/address/domains` | an account | `tenancy.own_domains` | — | no | yes | yes | yes | yes | yes | yes | yes |
| `tenancy_domain_check` | `POST /api/v1/tenancy/address/domains/check` | an account | `tenancy.own_domains` | — | no | yes | yes | yes | yes | yes | yes | yes |
| `tenancy_domain_set` | `POST /api/v1/tenancy/address/domains/set` | an account | `tenancy.own_domains` | — | no | yes | yes | yes | yes | yes | yes | yes |
| `tenancy_domain_remove` | `POST /api/v1/tenancy/address/domains/remove` | an account | `tenancy.own_domains` | — | no | yes | yes | yes | yes | yes | yes | yes |
| `providers_list` | `GET /api/v1/providers` | `providers:read` | — | — | no | no | yes | no | no | yes | yes | yes |
| `providers_connect` | `POST /api/v1/providers/connect` | `providers:manage` | — | — | no | no | yes | no | no | yes | no | yes |
| `providers_check` | `POST /api/v1/providers/check` | `providers:manage` | — | — | no | no | yes | no | no | yes | no | yes |
| `providers_use` | `POST /api/v1/providers/use` | `providers:manage` | — | — | no | no | yes | no | no | yes | no | yes |
| `providers_disconnect` | `POST /api/v1/providers/disconnect` | `providers:manage` | — | — | no | no | yes | no | no | yes | no | yes |
| `settings_list` | `GET /api/v1/settings` | `service:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `settings_save` | `POST /api/v1/settings/save` | `settings:manage` | — | — | no | no | yes | no | no | yes | no | yes |
| `updates_get` | `GET /api/v1/updates` | `service:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `updates_set` | `POST /api/v1/updates/set` | `service:manage` | — | — | no | no | yes | no | no | yes | no | yes |
| `updates_act` | `POST /api/v1/updates/act` | `service:manage` | — | — | no | no | yes | no | no | yes | no | yes |
| `dns_get` | `GET /api/v1/dns` | `service:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `dns_fix` | `POST /api/v1/dns/fix` | `service:manage` | — | — | no | no | yes | no | no | yes | no | yes |
| `dns_domain_get` | `GET /api/v1/dns/domain` | `service:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `database_get` | `GET /api/v1/database` | `service:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `database_vault_get` | `GET /api/v1/database/vault` | `service:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `hosts_list` | `GET /api/v1/hosts` | `service:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `hosts_add` | `POST /api/v1/hosts/add` | `service:manage` | — | — | no | no | yes | no | no | yes | no | yes |
| `hosts_check` | `POST /api/v1/hosts/check` | `service:manage` | — | — | no | no | yes | no | no | yes | no | yes |
| `hosts_remove` | `POST /api/v1/hosts/remove` | `service:manage` | — | — | no | no | yes | no | no | yes | no | yes |
| `tenancy_usage_get` | `GET /api/v1/tenancy/usage` | `insights:read` | — | — | no | no | yes | yes | no | yes | yes | yes |
| `tenancy_console_get` | `GET /api/v1/tenancy/console` | `customers:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `tenancy_admit` | `POST /api/v1/tenancy/admit` | `customers:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `tenancy_plan_set` | `POST /api/v1/tenancy/plan` | `customers:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `tenancy_sign_up_set` | `POST /api/v1/tenancy/sign-up` | `service:manage` | — | — | no | no | yes | no | no | yes | no | yes |
| `tenancy_invites_list` | `GET /api/v1/tenancy/invites` | `customers:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `tenancy_invite_make` | `POST /api/v1/tenancy/invites` | `invites:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `tenancy_invite_revoke` | `POST /api/v1/tenancy/invites/revoke` | `invites:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `tenancy_invite_preview` | `POST /api/v1/tenancy/invites/preview` | `invites:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `tenancy_invite_address` | `POST /api/v1/tenancy/invites/address` | `invites:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `tenancy_customer_form` | `GET /api/v1/tenancy/customers` | `customers:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `tenancy_customer_make` | `POST /api/v1/tenancy/customers` | `customers:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `tenancy_customer_get` | `GET /api/v1/tenancy/customers/{tenant}` | `customers:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `tenancy_suspend` | `POST /api/v1/tenancy/suspend` | `customers:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `tenancy_resume` | `POST /api/v1/tenancy/resume` | `customers:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `tenancy_welcome_send` | `POST /api/v1/tenancy/welcome` | `customers:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `tenancy_note_add` | `POST /api/v1/tenancy/notes` | `customers:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `tenancy_note_delete` | `POST /api/v1/tenancy/notes/delete` | `customers:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `tenancy_plans_get` | `GET /api/v1/tenancy/plans` | `billing:read` | — | — | no | no | yes | yes | no | no | yes | yes |
| `tenancy_plans_set` | `POST /api/v1/tenancy/plans` | `plans:manage` | — | — | no | no | yes | yes | no | no | no | yes |
| `tenancy_service_get` | `GET /api/v1/tenancy/service` | `service:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `tenancy_role_link_make` | `POST /api/v1/tenancy/role-link` | `staff:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `authz_roles_get` | `GET /api/v1/authz/roles` | `staff:read` | — | — | no | no | yes | no | yes | no | yes | yes |
| `authz_role_make` | `POST /api/v1/authz/roles/make` | `roles:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `authz_role_edit` | `POST /api/v1/authz/roles/edit` | `roles:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `authz_role_delete` | `POST /api/v1/authz/roles/delete` | `roles:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `authz_staff_get` | `GET /api/v1/authz/staff` | `staff:read` | — | — | no | no | yes | no | yes | no | yes | yes |
| `authz_grant` | `POST /api/v1/authz/grant` | `staff:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `authz_revoke` | `POST /api/v1/authz/revoke` | `staff:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `content_list` | `GET /api/v1/content` | `content:read` | — | — | no | no | yes | no | no | no | yes | yes |
| `content_save` | `POST /api/v1/content/save` | `content:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `content_publish` | `POST /api/v1/content/publish` | `content:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `content_unpublish` | `POST /api/v1/content/unpublish` | `content:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `content_delete` | `POST /api/v1/content/delete` | `content:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `content_restore` | `POST /api/v1/content/restore` | `content:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `content_preview` | `POST /api/v1/content/preview` | `content:read` | — | — | no | no | yes | no | no | no | yes | yes |
| `content_video_props` | `GET /api/v1/content/video-props` | `content:read` | — | — | no | no | yes | no | no | no | yes | yes |
| `site_pages_list` | `GET /api/v1/site/pages` | `content:read` | — | — | no | no | yes | no | no | no | yes | yes |
| `site_page_save` | `POST /api/v1/site/pages/save` | `content:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `site_page_restore` | `POST /api/v1/site/pages/restore` | `content:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `site_search_get` | `GET /api/v1/site/search` | `content:read` | — | — | no | no | yes | no | no | no | yes | yes |
| `site_verification_set` | `POST /api/v1/site/search/verification` | `content:manage` | — | — | no | no | yes | no | no | no | no | yes |
| `flags_list` | `GET /api/v1/flags` | `service:read` | — | — | no | no | yes | yes | yes | yes | yes | yes |
| `flags_set` | `POST /api/v1/flags/set` | `settings:manage` | — | — | no | no | yes | no | no | yes | no | yes |
