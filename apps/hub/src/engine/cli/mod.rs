//! `devagotchi hub …`: the hub's command line. It reads the verbs, runs the operator's
//! commands on the hub's host (each recorded on the audit chain), and hands `serve` to
//! [`crate::deployment::serve`]. The commands themselves live with their domains: `machines::cli`,
//! `identity::cli`, `identity::connect`.

use std::{ffi::OsString, path::PathBuf, process::ExitCode};

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::{config, store};
use crate::{clients::notify, identity, machines, ops, ops::audit::Audit, site};

pub(crate) const USAGE: &str = "Usage:\n  devagotchi hub serve --state-dir ABS_PATH --config ABS_JSON\n  devagotchi hub enroll --state-dir ABS_PATH [--config ABS_JSON] --device NAME\n  devagotchi hub revoke --state-dir ABS_PATH [--config ABS_JSON] --device NAME\n  devagotchi hub devices --state-dir ABS_PATH [--config ABS_JSON]\n  devagotchi hub owner --state-dir ABS_PATH --config ABS_JSON [--name NAME] [--replace]\n  devagotchi hub role-link --state-dir ABS_PATH --config ABS_JSON [--role operator|staff]\n  devagotchi hub claim-link --state-dir ABS_PATH --config ABS_JSON [--new]\n  devagotchi hub builtin-password --state-dir ABS_PATH --config ABS_JSON --password-stdin\n  devagotchi hub set-password --state-dir ABS_PATH --config ABS_JSON --account ID --email ADDRESS --password-stdin\n  devagotchi hub test-accounts --state-dir ABS_PATH --config ABS_JSON [--admin-email ADDRESS] [--user-email ADDRESS]\n  devagotchi hub connect-nomen --state-dir ABS_PATH --config ABS_JSON --issuer URL --client-id ID --project ID\n  devagotchi hub ready --config ABS_JSON\n  devagotchi hub check-site ABS_DIR\n  devagotchi hub check-mail --config ABS_JSON [--to ADDRESS]\n  devagotchi hub analytics-resend --config ABS_JSON\n  devagotchi hub providers connect ENTRY --state-dir ABS_PATH --config ABS_JSON [--kind KIND] [--label LABEL]\n  devagotchi hub dns status --state-dir ABS_PATH --config ABS_JSON\n  devagotchi hub dns fix --state-dir ABS_PATH --config ABS_JSON [--host HOST]... [--replace HOST]... [--yes]\n  devagotchi hub dns domain (--name DOMAIN | --config ABS_JSON) [--json]\n  devagotchi hub dns prove PROVIDER --domain DOMAIN [--label LABEL] [--stdin] [--json]\n  devagotchi board <command> …            the agents' board in this project (board --help)\n\nserve starts the bastion: an authenticated Streamable HTTP MCP endpoint at /mcp that routes\nrun and the operation, file, process, settings and read_url tools to machines by name. It answers\nwhoami, get_recent_tool_calls, get_usage_stats and the lexicon's tools (dictionary_get,\nlexicon_resolve, lexicon_propose, lexicon_review, lexicon_handoff) itself, and serves /healthz,\n/readyz, RFC 9728 protected-resource metadata, and /link where machines' `devagotchi link` connects out.\nWith a `web` section, people sign in with Shippin at /account to see their machines;\n/api/v1/me returns the same view for a session or a bearer token. Put it behind the edge for TLS.\nOn SIGTERM or Ctrl-C it finishes the requests in flight, 5 seconds at most, then exits.\n\nenroll prints a one-time code (15 minutes) that binds one machine's key to NAME;\nrevoke cuts that machine off within seconds; devices lists enrolled machines. All three\nuse the hub's Postgres: the storage --config names, or DEVAGOTCHI_HUB_STORAGE_URL.\n\nowner (auth.mode hub) prints a one-time link (15 minutes) that makes the owner's passkey:\nthe first time it makes the owner's account, with the config's owner id if it names one;\nagain, it adds a passkey to the owner and ends the owner's other sessions; with --replace the\nlink also removes every other passkey of the owner (to take the account back).\n\nrole-link (a hosted hub) prints a one-time link (15 minutes) that gives a staff role, operator unless\n--role says staff, to the account that opens it signed in: how the first operator takes the role\nwith their own account, which keeps its own space. Later ones come from the operator page.\n\nclaim-link (auth.mode hub, a config that names no owner) prints the live link to claim the hub\nin a browser while nobody has (the one it printed when it started, while its hour lasts; a fresh\none past it, or with --new), on the hub's proven sign-in name, with what an AI does with it:\npaste it to the person now. It prints nothing once the hub is claimed.\n\nbuiltin-password (auth.mode hub) sets a new password on the hub's built-in account (username\nadmin), piped to stdin with --password-stdin: the only way to reset it. Its sessions end.\n\nset-password (auth.mode hub) sets or replaces the local password of an existing account ID, for\nthe login address --email names (not a mailbox it proves). Run it on the hub's host with the hub's\nconfig and state, and pipe one UTF-8 password (8 to 4096 bytes) to stdin with --password-stdin:\nnever an argument, never typed into a terminal. An address another account uses is refused. The\naccount's browser sessions end; its passkeys, sign-ins and AI connections stay. No account is made.\n\ntest-accounts (auth.mode hub) gives two logins to develop and test with: admin, the hub's owner\n(made if there is none), and user, an ordinary account (made if there is none), at\nadmin@devagotchi.test and user@devagotchi.test unless named (.test reaches no mailbox). Each run\nprints two new passwords to stdout, once; the old ones stop working and the user's sessions end.\n\nconnect-nomen joins this hub to a Nomen with the approval of someone who manages its project: it\nshows a code to confirm on any device through the devagotchi-cli app (--client-id) of the hub's\nNomen project (--project), then adds the hub's own apps to that project (the key Nomen makes is\nwritten to the state directory, owner-only, and nowhere else), keeps the hub's own accounts and\nowner (auth.mode hub), adds the sign-in nomen and auth.nomen for Nomen's tokens at /mcp, and\nkeeps a copy of the old config. --issuer is that Nomen's https URL; there is no built-in one.\n\nready asks the hub on this host for /readyz, on the address its config listens on (loopback when\nit listens on every address), and exits 0 when it answers ready: it takes requests and reaches its\nstore, and is not stopping. A container's healthcheck runs it.\n\ncheck-site reads and checks a site directory (apps/hub/README.md, \"The site\") as serve would, and\nsays what is wrong and where; serve follows its site.dir and serves a change once it checks out.\n\ncheck-mail (auth.mode hub) connects to auth.email's mail server as serve would, negotiates TLS and\nsigns in as its user, sending nothing; with --to it also sends one email that says this hub's mail\nworks, to read in that mailbox. It prints the server's refusal and never the password; the running\nhub reports the same in /healthz under mail.\n\nanalytics-resend marks every board event in the hub's Postgres to be sent to ClickHouse again,\nas after a ClickHouse that lost its data: the running hub sends them, and ClickHouse keeps one\nrow per event. /healthz reports the export under analytics.\n\nproviders connect (auth.mode hub) connects the hub's own account at the catalog entry ENTRY\n(cloudflare, postmark, ...), as Cloud Admin's Providers screen does: it asks each credential at\nthe terminal, a secret one without echo, or reads one line each from stdin in the entry's order;\nnever from an argument or the environment. The provider checks them before anything is kept.\n\ndns status says, for each of the service's hosts, what the DNS provider in use holds and what it\nshould (an A record to DEVAGOTCHI_HUB_PUBLIC_IPV4, an AAAA to _IPV6 when set, DNS only). dns fix\nprints its plan and sets the records once yes is typed (or with --yes): only those hosts, only\ntheir address records; a CNAME or proxied record only at a host --replace names. Each change is\non the audit chain.\n\ndns domain says who answers a domain's DNS (from its nameservers, matched to the DNS catalog),\nwhere it is registered and until when (RDAP), and what to do next, with the pages to do it: the\ndomain --name names, or the service's own from --config. It asks the resolver and RDAP only.\n\ndns prove runs one DNS adapter against its vendor's real service with your own credentials:\nit makes, reads, changes and deletes one TXT record under a test label (_dns-proof unless\n--label says) in DOMAIN's zone, and says each step. The credentials are asked at the terminal,\na secret one without echo, or read from stdin one line each with --stdin; never kept. A run\nthat passes is what releases the adapter (tests/dns_live.py records it).";

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Command {
    Help,
    Serve {
        state: PathBuf,
        config: PathBuf,
    },
    Enroll {
        state: PathBuf,
        config: Option<PathBuf>,
        device: String,
    },
    Revoke {
        state: PathBuf,
        config: Option<PathBuf>,
        device: String,
    },
    Devices {
        state: PathBuf,
        config: Option<PathBuf>,
    },
    Owner {
        state: PathBuf,
        config: PathBuf,
        name: Option<String>,
        /// The link removes every other passkey of the owner when used.
        replace: bool,
    },
    /// A one-time link that gives a staff role to the signed-in account that opens it, on a
    /// hosted hub (`identity::accounts::roles`): how its first operator takes the role.
    RoleLink {
        state: PathBuf,
        config: PathBuf,
        role: identity::accounts::roles::Role,
    },
    /// A new claim link for an unclaimed hub, replacing the one it printed at start: how the
    /// installer hands the founder the claim without reading the hub's log. Refuses when the
    /// config names who runs the hub; prints nothing when it is claimed.
    ClaimLink {
        state: PathBuf,
        config: PathBuf,
        /// Replace the live link with a new one (`--new`).
        new: bool,
    },
    /// A new password for the built-in account, from stdin: the only way to reset it (ADR 0020).
    BuiltinPassword {
        state: PathBuf,
        config: PathBuf,
    },
    ConnectNomen(identity::connect::Connect),
    /// Whether the hub on this host answers `/readyz` (`serve::cli`): a container's healthcheck.
    Ready(PathBuf),
    SetPassword(identity::cli::SetPassword),
    /// An admin (the owner) and a user login to develop and test with, new passwords each run.
    TestAccounts(identity::cli::TestAccounts),
    /// Read and check a site directory as `serve` would, and say whether it checks out.
    CheckSite {
        dir: PathBuf,
    },
    /// Connect to `auth.email`'s mail server and sign in as `serve` would, sending nothing;
    /// with `to`, also send one email that says this hub's mail works.
    CheckMail {
        config: PathBuf,
        to: Option<String>,
    },
    /// Mark every board event to be sent to ClickHouse again (a ClickHouse that lost its
    /// data); the running hub sends them.
    AnalyticsResend {
        config: PathBuf,
    },
    /// `providers connect …` (`providers::cli`) and `dns status|fix …` (`dns::cli`).
    Providers(crate::ops::providers::cli::ProvidersCommand),
    Dns(crate::deployment::dns::cli::DnsCommand),
}

pub(crate) fn parse_args(args: impl IntoIterator<Item = OsString>) -> BridgeResult<Command> {
    let mut args: Vec<OsString> = args.into_iter().collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        return Ok(Command::Help);
    }
    // `serve` is the verb's name in the nested command line; the bare form still works.
    if args.first().is_some_and(|a| a == "serve") {
        args.remove(0);
    }
    // A verb whose domain reads the rest of the line.
    let first = args.first().and_then(|a| a.to_str()).map(str::to_string);
    match first.as_deref() {
        Some("connect-nomen") => return parse_connect(args.split_off(1)),
        Some("owner") => return identity::cli::parse_owner(args.split_off(1)),
        Some("role-link") => return identity::cli::parse_role_link(args.split_off(1)),
        Some("claim-link") => return identity::cli::parse_claim_link(args.split_off(1)),
        Some("set-password") => return identity::cli::parse_set_password(args.split_off(1)),
        Some("builtin-password") => {
            return identity::cli::parse_builtin_password(args.split_off(1));
        }
        Some("test-accounts") => return identity::cli::parse_test_accounts(args.split_off(1)),
        Some("check-mail") => return parse_check_mail(args.split_off(1)),
        Some("ready") => return crate::deployment::serve::cli::parse(args.split_off(1)),
        Some("providers") => return crate::ops::providers::cli::parse(args.split_off(1)),
        Some("dns") => return crate::deployment::dns::cli::parse(args.split_off(1)),
        _ => {}
    }
    if args.first().is_some_and(|a| a == "analytics-resend") {
        let rest = args.split_off(1);
        return match rest.as_slice() {
            [flag, config] if flag == "--config" && std::path::Path::new(config).is_absolute() => {
                Ok(Command::AnalyticsResend {
                    config: PathBuf::from(config),
                })
            }
            _ => Err(BridgeError::new(
                "invalid_cli",
                "analytics-resend needs --config ABS_JSON",
            )),
        };
    }
    if args.first().is_some_and(|a| a == "check-site") {
        return match args.get(1).map(PathBuf::from) {
            Some(dir) if args.len() == 2 && dir.is_absolute() => Ok(Command::CheckSite { dir }),
            _ => Err(BridgeError::new(
                "invalid_cli",
                "check-site needs one ABS_DIR, the site directory",
            )),
        };
    }
    let verb = match args.first().and_then(|a| a.to_str()) {
        Some(v @ ("enroll" | "revoke" | "devices")) => {
            let v = v.to_string();
            args.remove(0);
            Some(v)
        }
        _ => None,
    };
    let (mut state, mut config, mut device) = (None, None, None);
    let mut iter = args.into_iter();
    while let Some(flag) = iter.next() {
        let value = iter
            .next()
            .ok_or_else(|| BridgeError::new("invalid_cli", "flag without a value"))?;
        match flag.to_str() {
            Some("--state-dir") if state.is_none() => state = Some(PathBuf::from(value)),
            Some("--config") if config.is_none() => config = Some(PathBuf::from(value)),
            Some("--device") if device.is_none() && verb.is_some() => {
                device = Some(value.to_string_lossy().into_owned())
            }
            _ => return Err(BridgeError::new("invalid_cli", "unexpected flag")),
        }
    }
    let state = state
        .filter(|s| s.is_absolute())
        .ok_or_else(|| BridgeError::new("invalid_cli", "--state-dir ABS_PATH is required"))?;
    match (verb.as_deref(), config, device) {
        (None, Some(config), None) if config.is_absolute() => Ok(Command::Serve { state, config }),
        (Some(_), Some(config), _) if !config.is_absolute() => Err(BridgeError::new(
            "invalid_cli",
            "--config must be an absolute path",
        )),
        (Some("enroll"), config, Some(device)) => Ok(Command::Enroll {
            state,
            config,
            device,
        }),
        (Some("revoke"), config, Some(device)) => Ok(Command::Revoke {
            state,
            config,
            device,
        }),
        (Some("devices"), config, None) => Ok(Command::Devices { state, config }),
        _ => Err(BridgeError::new(
            "invalid_cli",
            "see --help for the accepted forms",
        )),
    }
}

fn parse_connect(args: Vec<OsString>) -> BridgeResult<Command> {
    let (mut state, mut config, mut client, mut project, mut issuer) =
        (None, None, None, None, None);
    let mut iter = args.into_iter();
    while let Some(flag) = iter.next() {
        let value = iter
            .next()
            .ok_or_else(|| BridgeError::new("invalid_cli", "flag without a value"))?;
        let text = value.to_string_lossy().into_owned();
        match flag.to_str() {
            Some("--state-dir") if state.is_none() => state = Some(PathBuf::from(value)),
            Some("--config") if config.is_none() => config = Some(PathBuf::from(value)),
            Some("--client-id") if client.is_none() => client = Some(text),
            Some("--project") if project.is_none() => project = Some(text),
            Some("--issuer") if issuer.is_none() => issuer = Some(text),
            _ => return Err(BridgeError::new("invalid_cli", "unexpected flag")),
        }
    }
    match (state, config, client, project) {
        (Some(state), Some(config), Some(client_id), Some(project))
            if state.is_absolute() && config.is_absolute() =>
        {
            Ok(Command::ConnectNomen(identity::connect::Connect {
                state,
                config,
                issuer: issuer.ok_or_else(|| {
                    BridgeError::new(
                        "invalid_cli",
                        "connect-nomen needs --issuer URL (the Nomen's https address)",
                    )
                })?,
                client_id,
                project,
            }))
        }
        _ => Err(BridgeError::new(
            "invalid_cli",
            "connect-nomen needs --state-dir ABS_PATH --config ABS_JSON --issuer URL --client-id ID --project ID",
        )),
    }
}

fn parse_check_mail(args: Vec<OsString>) -> BridgeResult<Command> {
    let (mut config, mut to) = (None, None);
    let mut iter = args.into_iter();
    while let Some(flag) = iter.next() {
        let value = iter
            .next()
            .ok_or_else(|| BridgeError::new("invalid_cli", "flag without a value"))?;
        match flag.to_str() {
            Some("--config") if config.is_none() => config = Some(PathBuf::from(value)),
            Some("--to") if to.is_none() => {
                let address = value.to_string_lossy().into_owned();
                if notify::mail::model::address_of(&address).is_none() {
                    return Err(BridgeError::new(
                        "invalid_cli",
                        "--to needs an email address",
                    ));
                }
                to = Some(address);
            }
            _ => return Err(BridgeError::new("invalid_cli", "unexpected flag")),
        }
    }
    match config {
        Some(config) if config.is_absolute() => Ok(Command::CheckMail { config, to }),
        _ => Err(BridgeError::new(
            "invalid_cli",
            "check-mail needs --config ABS_JSON [--to ADDRESS]",
        )),
    }
}

pub(crate) fn manage(command: Command) -> BridgeResult<()> {
    match command {
        Command::Enroll {
            state,
            config,
            device,
        } => machines::cli::enroll(&state, config.as_deref(), &device)?,
        Command::Revoke {
            state,
            config,
            device,
        } => machines::cli::revoke(&state, config.as_deref(), &device)?,
        Command::Devices { state, config } => machines::cli::devices(&state, config.as_deref())?,
        Command::RoleLink {
            state,
            config,
            role,
        } => {
            let config = config::read(&config)?;
            if !config.has_accounts() || !config.hosting().is_hosted() {
                return Err(BridgeError::new(
                    "invalid_cli",
                    "role-link is for a hosted hub with its own accounts (auth.mode hub, tenancy.mode multi)",
                ));
            }
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|error| BridgeError::new("runtime", error.to_string()))?;
            let token = runtime.block_on(async {
                let accounts = identity::accounts_at(&state, &config).await?;
                accounts.issue_role_link(role, "server").await
            })?;
            // The link is the one secret this prints; it goes to stdout only, once.
            println!(
                "{}/account/role#{token}",
                config.public_url.trim_end_matches('/')
            );
            eprintln!(
                "One-time link that gives the {} role to the account that opens it, signed in; valid {} minutes, once.\nOpen it, sign in or sign up with your own account, and take the role: your account page then leads to the operator page.",
                role.as_str(),
                identity::accounts::LINK_TTL_SECS / 60,
            );
        }
        Command::ClaimLink { state, config, new } => {
            identity::cli::print_claim_link(&state, &config::read(&config)?, new)?
        }
        Command::BuiltinPassword { state, config } => {
            identity::cli::builtin_password(&state, &config::read(&config)?)?
        }
        Command::Owner {
            state,
            config,
            name,
            replace,
        } => {
            let config = config::read(&config)?;
            if !config.has_accounts() {
                return Err(BridgeError::new(
                    "invalid_cli",
                    "owner is for a hub with its own accounts (auth.mode hub)",
                ));
            }
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|error| BridgeError::new("runtime", error.to_string()))?;
            let (owner, token) = runtime.block_on(async {
                let accounts = identity::accounts_at(&state, &config).await?;
                let owner = accounts
                    .ensure_owner(
                        config.owner_id(),
                        name.as_deref().unwrap_or("Owner"),
                        crate::engine::system::random::<16>(),
                    )
                    .await?;
                let token = if replace {
                    accounts
                        .issue_replacing_link(identity::accounts::LinkPurpose::Owner, &owner.id)
                        .await?
                } else {
                    accounts
                        .issue_link(identity::accounts::LinkPurpose::Owner, &owner.id)
                        .await?
                };
                // The link itself is never audited or logged; only that one was issued.
                let audit = Audit::new(accounts.store().clone());
                ops::audit::operator_event(&audit, "account.owner_link", &owner.id, "", "ok")
                    .await?;
                Ok::<_, BridgeError>((owner, token))
            })?;
            // The link is the one secret this prints; it goes to stdout only, once.
            println!("{}/owner#{token}", config.auth_url());
            eprintln!(
                "One-time link for the owner ({}), valid {} minutes; any earlier unused one no longer works.\nOpen it to make a passkey or set a local email and password. Using it ends the owner's other sessions{}.",
                owner.id,
                identity::accounts::LINK_TTL_SECS / 60,
                if replace {
                    " and removes every other passkey of the owner"
                } else {
                    " (add --replace to also remove the owner's other passkeys)"
                }
            );
        }
        Command::SetPassword(options) => identity::cli::set_password(options)?,
        Command::Ready(config) => crate::deployment::serve::cli::ready(&config)?,
        Command::TestAccounts(options) => identity::cli::test_accounts(options)?,
        Command::ConnectNomen(connect) => {
            config::prepare_state_dir(&connect.state)?;
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|error| BridgeError::new("runtime", error.to_string()))?;
            runtime.block_on(async {
                identity::connect::run(&connect, &mut std::io::stderr()).await?;
                let store = store::for_command(&connect.state, Some(&connect.config)).await?;
                ops::audit::operator_event(&Audit::new(store), "nomen.connect", "", "", "ok").await
            })?;
        }
        Command::CheckSite { dir } => {
            let site = site::Site::load(&dir).map_err(|why| {
                BridgeError::new("invalid_site", format!("{}: {why}", dir.display()))
            })?;
            println!(
                "site {} ({}) checks out: {}",
                site.name(),
                site.info.mcp.name,
                dir.display()
            );
        }
        Command::AnalyticsResend { config } => {
            let config = config::read(&config)?;
            let url = store::postgres_url(config.storage_url())?;
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|error| BridgeError::new("runtime", error.to_string()))?;
            runtime.block_on(async {
                let schema = store::schema_for(config.storage_schema());
                let store = store::open_in(&url, schema.as_deref()).await?;
                let marked = ops::warehouse::resend(&store).await?;
                println!(
                    "marked {marked} board events to send again; the running hub sends them to ClickHouse, which keeps one row per event"
                );
                Ok::<_, BridgeError>(())
            })?;
        }
        Command::CheckMail { config, to } => {
            let config = std::sync::Arc::new(config::read(&config)?);
            if config.sign_ins().1.is_none() {
                return Err(BridgeError::new(
                    "invalid_config",
                    "check-mail is for a hub that sends mail (auth.mode hub with auth.email); this config names no mail server",
                ));
            }
            // The URL and the password are read as serve reads them: a variable that is not
            // set is the first thing this reports. The install's own server, as the running hub
            // uses it while no email provider is in use (Cloud Admin › Settings › Email).
            let mail = notify::mail::service::Mail::new(None, config.clone())
                .map_err(|why| BridgeError::new("invalid_config", why))?;
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|error| BridgeError::new("runtime", error.to_string()))?;
            runtime.block_on(async {
                let server = mail
                    .check()
                    .await
                    .map_err(|why| BridgeError::new("mail", why.message))?;
                println!("mail server {server} accepts this hub");
                if let Some(to) = &to {
                    let from = format!("`devagotchi hub check-mail --to {to}` on the hub's host");
                    let (subject, body) = notify::mail::service::test_letter(
                        &config.site().name(),
                        &config.public_url,
                        &from,
                    );
                    mail.send(notify::mail::model::Purpose::Test, to, &subject, &body)
                        .await
                        .map_err(|why| BridgeError::new("mail", why.message))?;
                    println!("sent the mail check to {to}: read it there");
                }
                Ok::<_, BridgeError>(())
            })?;
        }
        Command::Providers(command) => crate::ops::providers::cli::run(command)?,
        Command::Dns(command) => crate::deployment::dns::cli::run(command)?,
        Command::Help | Command::Serve { .. } => unreachable!(),
    }
    Ok(())
}

/// The hub's command line: `serve …`, `enroll …`, `revoke …`, `devices …`, `board …`, or `--help`.
pub(crate) fn main(args: Vec<OsString>) -> ExitCode {
    let (state_dir, config_path) = match parse_args(args) {
        Ok(Command::Serve { state, config }) => (state, config),
        Ok(Command::Help) => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Ok(command) => {
            return match manage(command) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("devagotchi hub: {error}");
                    ExitCode::FAILURE
                }
            };
        }
        Err(error) => {
            eprintln!("devagotchi hub: {error}\n\n{USAGE}");
            return ExitCode::from(64);
        }
    };
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("devagotchi hub: runtime: {error}");
            return ExitCode::FAILURE;
        }
    };
    let extensions = crate::commercial::extensions::Extensions::core();
    let serve = crate::deployment::serve::run(state_dir, config_path, extensions);
    match runtime.block_on(serve) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("devagotchi hub: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests;
