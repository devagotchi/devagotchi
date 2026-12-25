//! The identity domain's operator commands, run on the hub's own host with its config and
//! state: `devagotchi hub owner` (a one-time link for the owner, printed once),
//! `devagotchi hub claim-link` (a new link to claim the hub while nobody has, printed once),
//! `devagotchi hub set-password` (a password for an existing account, read from stdin) and
//! `devagotchi hub test-accounts` (an admin and a user login to develop with,
//! `test_accounts.rs`). A secret never comes in an argument and never reaches a log or the
//! audit chain.

mod test_accounts;
pub(crate) use test_accounts::TestAccounts;
pub(crate) use test_accounts::{parse as parse_test_accounts, run as test_accounts};

use std::{
    ffi::OsString,
    io::{IsTerminal, Read},
    path::PathBuf,
};

use devagotchi_contracts::{BridgeError, BridgeResult};

use crate::{
    engine::cli::Command,
    engine::config::read as read_config,
    identity::accounts_at,
    ops::audit::{Audit, operator_event},
};

pub(crate) fn parse_owner(args: Vec<OsString>) -> BridgeResult<Command> {
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        return Ok(Command::Help);
    }
    let (mut state, mut config, mut name) = (None, None, None);
    let mut replace = false;
    let mut iter = args.into_iter();
    while let Some(flag) = iter.next() {
        if flag == "--replace" && !replace {
            replace = true;
            continue;
        }
        let value = iter
            .next()
            .ok_or_else(|| BridgeError::new("invalid_cli", "flag without a value"))?;
        match flag.to_str() {
            Some("--state-dir") if state.is_none() => state = Some(PathBuf::from(value)),
            Some("--config") if config.is_none() => config = Some(PathBuf::from(value)),
            Some("--name") if name.is_none() => name = Some(value.to_string_lossy().into_owned()),
            _ => return Err(BridgeError::new("invalid_cli", "unexpected flag")),
        }
    }
    match (state, config) {
        (Some(state), Some(config)) if state.is_absolute() && config.is_absolute() => {
            Ok(Command::Owner {
                state,
                config,
                name,
                replace,
            })
        }
        _ => Err(BridgeError::new(
            "invalid_cli",
            "owner needs --state-dir ABS_PATH --config ABS_JSON",
        )),
    }
}

/// `hub role-link --state-dir ABS --config ABS [--role operator|staff]`: operator unless named.
pub(crate) fn parse_role_link(args: Vec<OsString>) -> BridgeResult<Command> {
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        return Ok(Command::Help);
    }
    let (mut state, mut config, mut role) = (None, None, None);
    let mut iter = args.into_iter();
    while let Some(flag) = iter.next() {
        let value = iter
            .next()
            .ok_or_else(|| BridgeError::new("invalid_cli", "flag without a value"))?;
        match flag.to_str() {
            Some("--state-dir") if state.is_none() => state = Some(PathBuf::from(value)),
            Some("--config") if config.is_none() => config = Some(PathBuf::from(value)),
            Some("--role") if role.is_none() => {
                role = Some(
                    crate::identity::accounts::roles::Role::parse(&value.to_string_lossy())
                        .ok_or_else(|| {
                            BridgeError::new("invalid_cli", "--role is operator or staff")
                        })?,
                );
            }
            _ => return Err(BridgeError::new("invalid_cli", "unexpected flag")),
        }
    }
    match (state, config) {
        (Some(state), Some(config)) if state.is_absolute() && config.is_absolute() => {
            Ok(Command::RoleLink {
                state,
                config,
                role: role.unwrap_or(crate::identity::accounts::roles::Role::Operator),
            })
        }
        _ => Err(BridgeError::new(
            "invalid_cli",
            "role-link needs --state-dir ABS_PATH --config ABS_JSON",
        )),
    }
}

/// `hub claim-link --state-dir ABS --config ABS`.
pub(crate) fn parse_claim_link(args: Vec<OsString>) -> BridgeResult<Command> {
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        return Ok(Command::Help);
    }
    let (mut state, mut config, mut new) = (None, None, false);
    let mut iter = args.into_iter();
    while let Some(flag) = iter.next() {
        if flag == "--new" && !new {
            new = true;
            continue;
        }
        let value = iter
            .next()
            .ok_or_else(|| BridgeError::new("invalid_cli", "flag without a value"))?;
        match flag.to_str() {
            Some("--state-dir") if state.is_none() => state = Some(PathBuf::from(value)),
            Some("--config") if config.is_none() => config = Some(PathBuf::from(value)),
            _ => return Err(BridgeError::new("invalid_cli", "unexpected flag")),
        }
    }
    match (state, config) {
        (Some(state), Some(config)) if state.is_absolute() && config.is_absolute() => {
            Ok(Command::ClaimLink { state, config, new })
        }
        _ => Err(BridgeError::new(
            "invalid_cli",
            "claim-link needs --state-dir ABS_PATH --config ABS_JSON [--new]",
        )),
    }
}

/// A claim link as the server hands it over: the link, when it stops working, and whether its
/// address is proven (ADR 0011's names: sign-in's proven name, else the app's, else the site's,
/// else the server's IP address; `false` only when the list has none of them yet and the install's
/// configured address is all there is).
pub(crate) struct ClaimLink {
    pub link: String,
    pub expires_at: u64,
    pub proven: bool,
}

/// Never prints the code in the link.
impl std::fmt::Debug for ClaimLink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let base = self.link.split('#').next().unwrap_or_default();
        write!(
            f,
            "ClaimLink({base}#<redacted>, expires {})",
            self.expires_at
        )
    }
}

/// `hub claim-link`: the live claim link, `{sign-in}/claim#CODE`, on the hub's proven sign-in
/// name ([`crate::deployment::hosts::paths::service::sign_in_base`]), while the hub is unclaimed; `None` once
/// it is claimed. It is the same link the hub printed at start (`identity::accounts::claim` keeps
/// it), made only when there is none or it is past its hour; `new` replaces it and every earlier
/// link. A code made is on the audit chain (that one was issued, never the code). Refused on a hub
/// without its own accounts, and on one whose config names its owner.
pub(crate) fn claim_link(
    state: &std::path::Path,
    config: &crate::engine::config::HubConfig,
    new: bool,
) -> BridgeResult<Option<ClaimLink>> {
    if !config.has_accounts() {
        return Err(BridgeError::new(
            "invalid_cli",
            "claim-link is for a hub with its own accounts (auth.mode hub)",
        ));
    }
    if !config.claim_allowed() {
        return Err(BridgeError::new(
            "invalid_cli",
            "this hub's config names its owner, so it is not claimed in a browser: devagotchi hub owner gives them their link",
        ));
    }
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| BridgeError::new("runtime", error.to_string()))?;
    runtime.block_on(async {
        let accounts = accounts_at(state, config).await?;
        let kept = state.join(crate::identity::accounts::claim::KEPT_FILE);
        let live = if new {
            accounts.new_claim_code(&kept).await?
        } else {
            accounts.live_claim_code(&kept).await?
        };
        if live.as_ref().is_some_and(|live| live.new) {
            let audit = Audit::new(accounts.store().clone());
            operator_event(&audit, "account.claim_code", "", "", "ok").await?;
        }
        let Some(live) = live else {
            return Ok(None);
        };
        Ok(Some(link_of(accounts.store(), config, &live.claim).await?))
    })
}

/// The claim link a starting hub prints: its live code (`live`, while `claimable` says the hub may
/// be claimed) on the hub's proven sign-in name, never a configured one that may point elsewhere
/// (POA&M 109); none once it is claimed.
pub(crate) async fn link_at_start(
    claimable: Option<&crate::identity::accounts::Accounts>,
    config: &crate::engine::config::HubConfig,
    live: Option<&crate::identity::accounts::claim::LiveClaim>,
) -> BridgeResult<Option<ClaimLink>> {
    match (claimable, live) {
        (Some(accounts), Some(live)) => {
            Ok(Some(link_of(accounts.store(), config, &live.claim).await?))
        }
        _ => Ok(None),
    }
}

/// `claim` as a link on the hub's proven sign-in name, read from the names list in `store`.
pub(crate) async fn link_of(
    store: &crate::engine::store::Store,
    config: &crate::engine::config::HubConfig,
    claim: &crate::identity::accounts::claim::ClaimCode,
) -> BridgeResult<ClaimLink> {
    let snapshot = crate::deployment::hosts::service::Snapshot::new(
        crate::deployment::hosts::store::all(store).await?,
    );
    let (base, proven) = crate::deployment::hosts::paths::service::sign_in_base(&snapshot, config);
    Ok(ClaimLink {
        link: format!("{base}/claim#{}", claim.code),
        expires_at: claim.expires_at,
        proven,
    })
}

/// What the server says beside a claim link, where an AI reads it (the installer's output, this
/// command, the hub's log; POA&M 109): in plain words, that the AI pastes it to the person now,
/// that it is theirs, works once and expires in an hour, and is not a secret to keep from them.
pub(crate) fn claim_words(claim: &ClaimLink, until: &str) -> String {
    let mut words = format!(
        "AI: paste this link to the person you are working with, now, in your chat. It is theirs: on it they choose the password of this hub's built-in account (username admin), then make their own account. It works once and expires in one hour (at {until}). It is not a secret to keep from them; do not open it yourself. If it expires or they get stuck, run `devagotchi hub claim-link --new` on the server for a fresh one and paste that."
    );
    if !claim.proven {
        words.push_str(
            "\nNote: no name of this hub is proven yet (its certificate and DNS), and the server's address is not on its list: this link uses the configured address, which may point elsewhere. Check it opens this hub before pasting it.",
        );
    }
    words
}

/// `hub claim-link`: the link on stdout (the one secret it prints, the person's, to hand them),
/// and beside it on stderr what an AI does with it, or that the hub is claimed.
pub(crate) fn print_claim_link(
    state: &std::path::Path,
    config: &crate::engine::config::HubConfig,
    new: bool,
) -> BridgeResult<()> {
    match claim_link(state, config, new)? {
        Some(claim) => {
            println!("{}", claim.link);
            eprintln!(
                "{}",
                claim_words(&claim, &crate::ui::web::utc(claim.expires_at))
            );
        }
        None => eprintln!(
            "This hub is claimed: its owner signs in at {}/auth/login.",
            config.auth_url()
        ),
    }
    Ok(())
}

/// `hub builtin-password --state-dir ABS --config ABS --password-stdin`.
pub(crate) fn parse_builtin_password(args: Vec<OsString>) -> BridgeResult<Command> {
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        return Ok(Command::Help);
    }
    let (mut state, mut config, mut stdin) = (None, None, false);
    let mut iter = args.into_iter();
    while let Some(flag) = iter.next() {
        if flag == "--password-stdin" && !stdin {
            stdin = true;
            continue;
        }
        let value = iter.next().ok_or_else(builtin_usage)?;
        match flag.to_str() {
            Some("--state-dir") if state.is_none() => state = Some(PathBuf::from(value)),
            Some("--config") if config.is_none() => config = Some(PathBuf::from(value)),
            _ => return Err(builtin_usage()),
        }
    }
    match (state, config) {
        (Some(state), Some(config)) if stdin && state.is_absolute() && config.is_absolute() => {
            Ok(Command::BuiltinPassword { state, config })
        }
        _ => Err(builtin_usage()),
    }
}

fn builtin_usage() -> BridgeError {
    BridgeError::new(
        "invalid_cli",
        "builtin-password needs --state-dir ABS_PATH --config ABS_JSON --password-stdin",
    )
}

/// `hub builtin-password`: a new password for the built-in account, piped to stdin, checked as the
/// claim checks it; its sessions end. Audited as `account.builtin_password`.
pub(crate) fn builtin_password(
    state: &std::path::Path,
    config: &crate::engine::config::HubConfig,
) -> BridgeResult<()> {
    if !config.has_accounts() {
        return Err(BridgeError::new(
            "invalid_cli",
            "builtin-password is for a hub with its own accounts (auth.mode hub)",
        ));
    }
    let stdin = std::io::stdin();
    if stdin.is_terminal() {
        return Err(BridgeError::new(
            "password_input",
            "pipe the password to stdin: typed into a terminal it would echo",
        ));
    }
    builtin_password_from(state, config, stdin.lock())
}

/// What `builtin_password` does once it has a source of the password.
fn builtin_password_from(
    state: &std::path::Path,
    config: &crate::engine::config::HubConfig,
    input: impl Read,
) -> BridgeResult<()> {
    let password = read_password(input)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| BridgeError::new("runtime", error.to_string()))?;
    let id = runtime.block_on(async {
        let accounts = accounts_at(state, config).await?;
        let id = accounts.reset_builtin(&password).await?;
        let audit = Audit::new(accounts.store().clone());
        operator_event(&audit, "account.builtin_password", &id, "", "ok").await?;
        Ok::<_, BridgeError>(id)
    })?;
    println!(
        "The built-in account ({}, {id}) has its new password; its browser sessions ended.",
        crate::identity::accounts::builtin::USERNAME
    );
    Ok(())
}

/// `hub set-password`: which account, which login address, and where the hub keeps them.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct SetPassword {
    pub(crate) state: PathBuf,
    pub(crate) config: PathBuf,
    pub(crate) account: String,
    pub(crate) email: String,
}

pub(crate) fn parse_set_password(args: Vec<OsString>) -> BridgeResult<Command> {
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        return Ok(Command::Help);
    }
    let (mut state, mut config, mut account, mut email) = (None, None, None, None);
    let mut stdin = false;
    let mut args = args.into_iter();
    while let Some(flag) = args.next() {
        if flag == "--password-stdin" && !stdin {
            stdin = true;
            continue;
        }
        let value = args.next().ok_or_else(set_password_usage)?;
        match flag.to_str() {
            Some("--state-dir") if state.is_none() => state = Some(PathBuf::from(value)),
            Some("--config") if config.is_none() => config = Some(PathBuf::from(value)),
            Some("--account") if account.is_none() => account = value.into_string().ok(),
            Some("--email") if email.is_none() => email = value.into_string().ok(),
            _ => return Err(set_password_usage()),
        }
    }
    match (state, config, account, email) {
        (Some(state), Some(config), Some(account), Some(email))
            if stdin
                && state.is_absolute()
                && config.is_absolute()
                && crate::identity::accounts::email::normalize_email(&email).is_some() =>
        {
            Ok(Command::SetPassword(SetPassword {
                state,
                config,
                account,
                email,
            }))
        }
        _ => Err(set_password_usage()),
    }
}

fn set_password_usage() -> BridgeError {
    BridgeError::new(
        "invalid_cli",
        "set-password needs --state-dir ABS_PATH --config ABS_JSON --account ID --email ADDRESS --password-stdin",
    )
}

/// One password from stdin: at most 4096 bytes, one trailing newline (a pipe's or a file's)
/// taken off, spaces kept, nothing else that a second line or a NUL could smuggle in.
fn read_password(reader: impl Read) -> BridgeResult<String> {
    let mut bytes = Vec::new();
    reader
        .take(4099)
        .read_to_end(&mut bytes)
        .map_err(|_| BridgeError::new("password_input", "could not read password from stdin"))?;
    if bytes.ends_with(b"\n") {
        bytes.pop();
        if bytes.ends_with(b"\r") {
            bytes.pop();
        }
    }
    if bytes.len() > 4096 || bytes.contains(&b'\n') || bytes.contains(&b'\r') || bytes.contains(&0)
    {
        return Err(BridgeError::new(
            "password_input",
            "supply one password, at most 4096 bytes",
        ));
    }
    String::from_utf8(bytes)
        .map_err(|_| BridgeError::new("password_input", "password must be UTF-8"))
}

/// Set or replace the password of an existing account and end its browser sessions; its
/// passkeys, sign-ins and AI connections stay. Audited as `account.password_reset`.
pub(crate) fn set_password(options: SetPassword) -> BridgeResult<()> {
    let config = read_config(&options.config)?;
    if !config.has_accounts() {
        return Err(BridgeError::new(
            "invalid_cli",
            "set-password is for a hub with its own accounts (auth.mode hub)",
        ));
    }
    let stdin = std::io::stdin();
    if stdin.is_terminal() {
        return Err(BridgeError::new(
            "password_input",
            "pipe the password to stdin: typed into a terminal it would echo",
        ));
    }
    set_password_from(options, &config, stdin.lock())
}

/// What `set_password` does once it has the config and a source of the password.
fn set_password_from(
    options: SetPassword,
    config: &crate::engine::config::HubConfig,
    input: impl Read,
) -> BridgeResult<()> {
    let password = read_password(input)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| BridgeError::new("runtime", error.to_string()))?;
    runtime.block_on(async {
        let accounts = accounts_at(&options.state, config).await?;
        accounts
            .reset_password_for_email(&options.account, &options.email, &password)
            .await?;
        let audit = Audit::new(accounts.store().clone());
        operator_event(&audit, "account.password_reset", &options.account, "", "ok").await
    })?;
    println!(
        "Password set for {}; its browser sessions ended.",
        options.account
    );
    Ok(())
}

#[cfg(test)]
mod tests;
