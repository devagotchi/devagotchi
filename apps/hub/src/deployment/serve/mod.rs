//! `devagotchi hub serve`: the running hub. [`run`] reads the config, opens the store and
//! every domain the config turns on, prints the ready line and listens until it is asked to
//! stop, then drains ([`service`]); [`http::router`] composes the domains' routes into one
//! router, with `/mcp` behind the bearer check.

use std::{env, net::SocketAddr, path::PathBuf, sync::Arc, time::Duration};

use axum::{Router, middleware, routing::get};
use devagotchi_contracts::{BridgeError, BridgeResult};
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};

pub(crate) mod cli;
pub(crate) mod http;
pub(crate) mod service;

use crate::{
    AppState, agenticff,
    clients::mcp::Hub,
    clients::notify,
    commercial::extensions,
    commercial::tenancy,
    connections,
    engine::config,
    engine::store,
    identity::{self, auth::Verifier, bearer},
    machines::{self, devices::Devices, link::Links, workflows},
    ops,
    ops::audit::Audit,
    site,
    site::offers,
    ui::web,
};

pub(crate) async fn run(
    state_dir: PathBuf,
    config_path: PathBuf,
    extensions: extensions::Extensions,
) -> BridgeResult<()> {
    // From the start, so a request to stop while it starts is kept until it serves.
    let stop = service::Stop::listen()?;
    let mut config = config::read(&config_path)?;
    config.extensions = extensions;
    let url = store::postgres_url(config.storage_url())?;
    let schema = store::schema_for(config.storage_schema());
    // The hub's tables, AgenticFF's, and an edition's own (`Extensions::with_migrations`).
    let board_store =
        store::open_with(&url, schema.as_deref(), &config.extensions.migrations).await?;
    let config = Arc::new(config);
    // Whether something is on (`crate::ops::flags`, ADR 0027) before anything asks, and the account streams live.
    config.flags().serve(board_store.clone(), &url).await?;
    config.live_events().serve(&url).await?;
    // The hub follows its site directory: a change is served without a restart, a bad one refused.
    if let Some(dir) = &config.site.dir {
        site::watch(config.site_cell(), PathBuf::from(dir), site::WATCH_EVERY);
    }
    // The state directory holds the hub's keys (VAPID, session, settings) and nothing else.
    config::prepare_state_dir(&state_dir)?;
    // Its one logging setup (`ops::observe`): the JSON-lines file a day in `<state>/logs` that a
    // diagnostics bundle reads (dev build and diagnostics, D2 and D5), standard error (plain on a
    // terminal, JSON lines otherwise), and OpenTelemetry's export when one is set.
    let mut observing = ops::observe::service::begin(&config, &state_dir, &board_store).await;
    let logs = observing.logs.clone();
    let observe_store = board_store.clone();
    let devices = Arc::new(Devices::new(board_store.clone()));
    let audit = Arc::new(Audit::new(board_store.clone()));
    audit
        .diagnostics
        .set_sources(crate::ops::diagnostics::Sources {
            logs,
            config: Some(config_path.clone()),
        });
    // A hub with its own accounts knows its owner from them, and refuses another in config.
    let accounts = if config.has_accounts() {
        let accounts = Arc::new(identity::configured_accounts(board_store.clone(), &config).await?);
        if let Some(owner) = accounts.owner().await? {
            config
                .learn_owner(&owner.id)
                .map_err(|why| BridgeError::new("invalid_config", why))?;
        }
        Some(accounts)
    } else {
        None
    };
    // Sign in with Google, GitHub, OpenID Connect and the email link: their secrets are read
    // now, so one that is missing stops the start rather than a sign-in later.
    let providers = if config.has_accounts() {
        Some(
            crate::identity::web::providers::Providers::from_config(&config)
                .map_err(|why| BridgeError::new("invalid_config", why))?
                .sealing_in(&state_dir)
                .map_err(|why| BridgeError::new("invalid_config", why))?,
        )
    } else {
        None
    };
    // The hub's one sender (`notify::mail`), keeping each send in the accounts' store, with the
    // install's own server when the config names one: its password is read now, so one that is
    // missing stops the start.
    let mail = match &accounts {
        Some(accounts) => Arc::new(
            notify::mail::service::Mail::new(Some(accounts.store().clone()), config.clone())
                .map_err(|why| BridgeError::new("invalid_config", why))?,
        ),
        None => Arc::new(notify::mail::service::Mail::off()),
    };
    // A tenant let in hears so by email when the hub can send mail (early access), through the
    // way mail goes at the moment it is let in.
    if let Some(accounts) = &accounts {
        accounts.on_admitted(crate::identity::web::email::announce_admissions(
            mail.clone(),
            config.clone(),
        ));
    }
    let passkeys = accounts.clone().and_then(|accounts| {
        crate::identity::web::passkeys::HubSignIn::new(config.clone(), accounts)
            .map(|hub| match providers {
                Some(providers) => hub.with_providers(providers),
                None => hub,
            })
            .map(|hub| Arc::new(hub.with_mail(mail.clone()).keeping_claim_in(&state_dir)))
    });
    // What the owner set on the settings page, over what the config file says.
    if let Some(hub) = &passkeys {
        hub.reload_providers().await?;
    }
    if let Some(accounts) = &accounts {
        crate::ops::settings::service::at_start(&config, accounts).await?;
        crate::commercial::tenancy::plans::store::apply_saved(&config, accounts).await?;
    }
    // A one-owner hub whose config names neither its owner nor its operators may be claimed
    // from the browser (`identity/accounts/claim/mod.rs`); its code is issued once the hub listens, below.
    // A hosted hub too, while nobody is set to run it: its owner is its operator.
    let claimable = match (&passkeys, &accounts) {
        (Some(_), Some(accounts)) if config.claim_allowed() => Some(accounts.clone()),
        _ => None,
    };
    let push = match (&config.web, &passkeys) {
        (None, None) => None,
        _ => Some(Arc::new(
            notify::push::Push::open(&state_dir, &config.public_url, devices.clone())?
                .mailing(passkeys.as_deref().map(notify::push::service::Mailing::of)),
        )),
    };
    // A hosted hub counts visits and its accounts' milestones for its operator, in its store.
    let analytics = match &accounts {
        Some(accounts) if config.hosting().counts_for_operator() => {
            Some(ops::analytics::Analytics::start_with(
                accounts.store().clone(),
                config.live_handle(),
                &config.public_url,
            ))
        }
        _ => None,
    };
    // A downloads directory that does not check out is logged and left out: the hub still
    // serves everything else, and /healthz says why /join is off.
    let downloads = machines::downloads::Downloads::load(config.downloads.as_deref()).map(Arc::new);
    // The UI's build: a directory the config or the environment names (the development
    // override), else the one built into this binary; one that does not check out is logged
    // and left out, and the approval screen then says how to fix it.
    let ui = crate::ui::web::ui_build::load(config.ui.as_deref()).map(Arc::new);
    // What a workflow's wait wakes on: a machine connecting or dropping, a phone turned on.
    let changes = Arc::new(tokio::sync::Notify::new());
    let links = Links::new(config.clone(), devices.clone(), audit.clone())
        .notifying(push.clone())
        .counting(analytics.clone())
        .signalling(changes.clone())
        .offering(downloads.as_ref().map(|d| d.version.clone()))
        .lacking(downloads.as_ref().map(|d| d.lacking()).unwrap_or_default());
    // A machine joins for an account only once its tenant is let in (early access).
    let links = Arc::new(match &accounts {
        Some(accounts) => links.gated(accounts.enroll_gate()),
        None => links,
    });
    // Machines on another build update themselves, checked hourly (`machines/link/updates.rs`).
    tokio::spawn(links.clone().auto_update_hourly());
    let workflows = accounts.clone().map(|accounts| {
        Arc::new(workflows::Workflows::new(
            accounts,
            changes,
            config.live_handle(),
        ))
    });
    // The site's offers on a hub with its own accounts: a provisioning token that is
    // missing stops the start (`config/shippin.rs`).
    let offers = match &accounts {
        Some(accounts) => Some(Arc::new(
            offers::Offers::from_config(&config, accounts.clone())
                .map_err(|why| BridgeError::new("invalid_config", why))?,
        )),
        None => None,
    };
    // Outside services the account's agents call through the hub (`connections.rs`): keys
    // sealed with the same key file as the settings page's secrets.
    let connections = match &accounts {
        Some(accounts) => Some(Arc::new(
            connections::Connections::new(
                accounts.clone(),
                identity::Sealer::open(&state_dir)
                    .map_err(|why| BridgeError::new("invalid_config", why))?,
            )
            .map_err(|why| BridgeError::new("invalid_config", why))?,
        )),
        None => None,
    };
    // The hub's own accounts at the catalog's providers (`providers`), sealed with the same key.
    let providers = match &accounts {
        Some(accounts) => Some(
            crate::ops::providers::service::Providers::new(
                accounts.store().clone(),
                identity::Sealer::open(&state_dir)
                    .map_err(|why| BridgeError::new("invalid_config", why))?,
            )
            .map_err(|why| BridgeError::new("invalid_config", why))?,
        ),
        None => None,
    };
    // Mail through the email provider in use, else the install's own server (`notify::mail`).
    if let Some(catalog) = &providers {
        mail.apply(Some(catalog)).await?;
    }
    let verifier = Arc::new(Verifier::from_hub_config(&config, &board_store, accounts).await?);
    let web = crate::identity::web::nomen::WebLogin::for_hub(&config, &state_dir, &board_store)?
        .map(Arc::new);
    let listen: SocketAddr = config
        .listen
        .parse()
        .map_err(|_| BridgeError::new("invalid_config", "listen"))?;
    let warehouse_store = board_store.clone();
    let signals_store = board_store.clone();
    let boards = Arc::new(agenticff::mcp::Boards::new(&config, board_store)?);
    if let Some(preferences) = boards.preferences() {
        links.set_preferences(preferences.clone());
    }
    // Board events to ClickHouse for statistics (ADR 0001): reported in /healthz, never
    // required for the boards themselves.
    if let Some(clickhouse) = &config.clickhouse {
        let password = std::env::var(config::CLICKHOUSE_PASSWORD_ENV).ok();
        let warehouse = Arc::new(ops::warehouse::Warehouse::new(
            clickhouse,
            warehouse_store,
            password,
        )?);
        tokio::spawn(warehouse.clone().run());
        boards.set_warehouse(Some(warehouse));
        tracing::info!(
            target: "hub",
            announce = true,
            "devagotchi hub: exporting board events to ClickHouse at {} (database {})",
            clickhouse.url, clickhouse.database
        );
    } else if let Some(hub) = &passkeys {
        // Else the ClickHouse the owner set on the settings page, if any. One it cannot
        // start is said here and on the page; the boards work without it.
        match ops::warehouse::start_stored(&boards, hub.accounts(), hub.sealer(), warehouse_store)
            .await
        {
            Ok(true) => tracing::info!(
                target: "hub",
                announce = true,
                "devagotchi hub: exporting board events to the ClickHouse set on the settings page"
            ),
            Ok(false) => {}
            Err(error) => tracing::warn!(
                target: "hub",
                announce = true,
                "devagotchi hub: ClickHouse from the settings page: {error}"
            ),
        }
    }
    // Signals to the operator's sinks (`notify/signals/`, docs/signals.md): each on its own task,
    // reported in /healthz, never holding back the hub or another sink.
    for config in &config.signals.sinks {
        let sink = Arc::new(notify::signals::Sink::new(
            config,
            signals_store.clone(),
            audit.clone(),
            |name| env::var(name).ok(),
        )?);
        boards.start_sink(&config.name, sink, true);
        tracing::info!(
            target: "hub",
            announce = true,
            "devagotchi hub: signals ({}) to sink {} at {}",
            notify::signals::SCHEMA,
            config.name,
            config.url
        );
    }
    // And the ones the owner set on /admin.
    if let Some(hub) = &passkeys {
        crate::ops::settings::web::sinks::start_saved(hub, &boards, &signals_store, &audit).await?;
    }
    let listener = agenticff::mcp::Boards::postgres_listener(&url).await?;
    tokio::spawn(boards.clone().listen_postgres(listener));
    if !boards.is_empty() {
        // Lapsed leases go back to their queue when they lapse: the reaper sleeps until
        // the next lease ends or a board changes. Claims also expire them lazily.
        tokio::spawn(boards.clone().reap_on_time());
    }
    let issue_store =
        Arc::new(agenticff::issue_lifecycle::IssueLifecycleStore::from_config(&config.github)?);
    // Where the service's names point (`dns`): the server's public address, deploy-time. One
    // that is not an address stops the start, as a bad config does.
    let dns = Arc::new(
        crate::deployment::dns::service::Dns::from_env(|name| env::var(name).ok())
            .map_err(|why| BridgeError::new("invalid_config", why))?,
    );
    // The tenants' own domains (`tenancy::address`): the resolvers a check asks, deploy-time.
    let domains = Arc::new(
        crate::commercial::tenancy::address::service::Domains::from_env(
            |name| env::var(name).ok(),
            std::fs::read_to_string("/etc/resolv.conf").ok().as_deref(),
        )
        .map_err(|why| BridgeError::new("invalid_config", why))?,
    );
    // The service's own names (`hosts`, ADR 0011): the edge each one's check dials, deploy-time.
    let names = Arc::new(crate::deployment::hosts::service::Names::from_env(|name| {
        env::var(name).ok()
    }));
    let state = AppState {
        verifier,
        hub: Hub {
            push,
            downloads,
            ui,
            config: config.clone(),
            audit,
            links,
            boards,
            analytics,
            workflows,
            offers,
            connections,
            providers,
            updates: Arc::new(crate::deployment::updates::service::Updates::from_env(
                |name| env::var(name).ok(),
            )),
            dns,
            domains,
            names,
            routed: Default::default(),
            sessions: Default::default(),
        },
        issue_store,
        web,
        passkeys,
    };

    // The service's own names (ADR 0011): the install's on the list, then checked on a timer.
    if let Some(sign_in) = state.passkeys.as_ref() {
        (state.hub)
            .start_names(sign_in.accounts().store().clone())
            .await?;
    }
    let app = http::router(state.clone());

    let listener = tokio::net::TcpListener::bind(listen)
        .await
        .map_err(|error| BridgeError::new("listen", format!("{listen}: {error}")))?;
    let _access_runtime = state.passkeys.as_ref().map(|sign_in| {
        crate::machines::access::AccessRuntime::start(
            sign_in.accounts().clone(),
            state.hub.links.clone(),
            state.hub.boards.clone(),
        )
    });
    // Unclaimed, the hub prints its live claim code each time it starts: the one it keeps
    // beside its private files while that still works, so a restart or a redeploy prints the
    // link the installer handed over again (POA&M 86); a new one only when it is missing or past
    // its time. Only once it listens, so a start that fails never replaces a code.
    let live = match &claimable {
        Some(accounts) => {
            accounts
                .live_claim_code(&state_dir.join(identity::accounts::claim::KEPT_FILE))
                .await?
        }
        None => None,
    };
    let claim_link = identity::cli::link_at_start(claimable.as_deref(), &config, live.as_ref());
    let claim_link = claim_link.await?;
    if live.as_ref().is_some_and(|live| live.new) {
        // That a code was issued, and when; never the code.
        state
            .hub
            .audit
            .record(&ops::audit::AuditEntry {
                subject: "hub",
                via: "start",
                tool: "account.claim_code",
                broker: "",
                operation_id: "",
                outcome: "ok",
            })
            .await?;
    }
    // Everything worth reading at start comes before the ready line callers wait for.
    ops::telemetry::service::start(config.clone(), state.hub.audit.clone());
    // The host's updater's report, read every minute for the alerts it raises (`crate::deployment::updates`).
    crate::deployment::updates::alerts::service::watch(
        state.hub.clone(),
        state.passkeys.as_ref().map(|hub| hub.accounts().clone()),
        state_dir.clone(),
    );
    crate::clients::mcp::service::follow_site(state.hub.sessions.clone(), config.site_cell());
    // Every tenant's live domain, in memory for the edge's certificate check, read again every
    // minute (another process may have added or removed one).
    if let Some(sign_in) = (state.passkeys.as_ref()).filter(|_| !config.tenancy.domains.is_empty())
    {
        let (domains, store) = (
            state.hub.domains.clone(),
            sign_in.accounts().store().clone(),
        );
        domains.reload(&store).await?;
        tokio::spawn(async move {
            let mut every = tokio::time::interval(Duration::from_secs(60));
            loop {
                every.tick().await;
                if let Err(error) = domains.reload(&store).await {
                    tracing::warn!(target: "hub", code = %error.code, "live domains: {}", error.message);
                }
            }
        });
    }
    // The levels, the gauges and the tasks that keep measurements, errors and traces (`ops::observe`).
    ops::observe::service::running(&mut observing, &state.hub, &observe_store).await;
    tracing::info!(target: "hub", announce = true, "{}", ops::telemetry::start_line(&config));
    if let Some(owner) = config.owner_id() {
        tracing::info!(target: "hub", announce = true, "devagotchi hub owner: {owner} reaches every broker");
    }
    if config.hosting().is_hosted() {
        // How many operators, never who: they are people's sign-ins.
        tracing::info!(
            target: "hub",
            announce = true,
            "devagotchi hub is hosted (tenancy multi): each person's account and tenant are made when they first connect; {} operator sign-ins configured",
            config.operators.len()
        );
    }
    if state.web.is_some() || state.passkeys.is_some() {
        tracing::info!(
            target: "hub",
            announce = true,
            "devagotchi hub web sign-in: {}/account",
            config.public_url.trim_end_matches('/')
        );
    }
    if state.passkeys.is_some() && !config.public_url.starts_with("https://") {
        tracing::warn!(
            target: "hub",
            announce = true,
            "devagotchi hub: signing people in over plain http on loopback, for tests only: its cookies reach any other service on this host's loopback"
        );
    }
    // The claim link is the one secret the hub writes to its log, on purpose: reading the
    // log takes the host or its container platform, which is what owning the hub takes. The
    // only event that says so (`on_purpose`), so the log's scrub leaves its words whole.
    if let Some(claim) = &claim_link {
        tracing::warn!(
            target: "hub",
            announce = true,
            on_purpose = "claim link",
            "devagotchi hub is unclaimed. The link to claim it:\n  {}\n{}\nOn this host: devagotchi hub claim-link --state-dir {} --config {} prints it again (--new for a fresh one).",
            claim.link,
            identity::cli::claim_words(claim, &web::utc(claim.expires_at)),
            state_dir.display(),
            config_path.display()
        );
    }
    tracing::info!(
        target: "hub",
        announce = true,
        "devagotchi hub ready: http://{listen}/mcp ({} brokers, auth {})",
        config.brokers.len(),
        match &config.auth {
            config::AuthConfig::Nomen { issuer, .. } => format!("nomen {issuer}"),
            config::AuthConfig::Oidc { issuer, .. } => format!("oidc {issuer}"),
            config::AuthConfig::Dev { .. } => "dev tokens".to_string(),
            config::AuthConfig::Hub { .. } => match config.auth.nomen() {
                Some(nomen) => format!("hub accounts, and nomen {}", nomen.issuer),
                None => "hub accounts".to_string(),
            },
        }
    );
    // Until a stop is asked for, then the bounded drain, `/readyz` saying so (`service`).
    let life = service::Lifecycle::new(Some(observe_store));
    let served = service::serve_until(listener, app, life, stop.requested(), service::DRAIN).await;
    tracing::info!(target: "hub", announce = true, "devagotchi hub stopped");
    // What is waiting to be exported goes before the process ends, a drain cut short too.
    let _ = tokio::task::spawn_blocking(move || observing.shutdown()).await;
    served
}

#[cfg(test)]
mod tests;
