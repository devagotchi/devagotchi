//! `devagotchi secret`: the secrets the setup keeps on this computer, by reference
//! (`vaultix://<project>/<environment>/<path>#<NAME>`), from a terminal, through the one seam
//! (`devagotchi_vault::source::this_computer`: the local store until the person has Vaultix). A
//! value goes in only here (a hidden prompt, or piped in for a script) or on the setup run's own
//! page; it comes out only to OpenSSH's askpass (`secret ssh`), never to a screen. `list` says
//! references and times, and where they are kept and where the key is.
//!
//! Also the askpass helper itself: ssh runs this binary with its prompt as the one argument and
//! [`devagotchi_vault::askpass::ENV`] naming the channel ([`askpass`], from `main`).

mod ssh_key;

use std::ffi::OsString;
use std::io::{IsTerminal, Read, Write};
use std::process::ExitCode;
use std::sync::Arc;

use devagotchi_vault::{
    askpass,
    name::{Folder, Name},
    reference::{Reference, SCHEME},
    refusal::VaultError,
    source::{self, MAX_VALUE_BYTES, SecretSource},
};
use zeroize::Zeroizing;

use crate::paths;

pub const USAGE: &str = "devagotchi secret — the passwords your AI uses for you but never sees.

What it is: a locked box on this computer, for what the setup needs before you have Vaultix (your
server's SSH password). You put a secret in yourself, typed at a hidden prompt here or on your
setup page, never in a chat. It is kept encrypted in your Devagotchi folder (.userdata/secrets),
under a reference written the way Vaultix writes one, vaultix://local/setup/servers/vm140#VM140_SSH_PASSWORD,
so your Vaultix can hold it later with nothing renamed. The key that opens it is kept by your
computer's own keychain (Windows Credential Manager, the macOS Keychain, the Secret Service on a
Linux desktop); a computer with none keeps it in a file only you can read, and `list` says so.
Your AI only ever says the name: when the setup signs in to your server, this program hands the
password to SSH itself, on this computer, and takes it out of everything SSH prints. No tool,
page or record shows the value.

Usage: devagotchi secret <command>

  set NAME|REFERENCE [--for PATH] [--stdin]  save a value: typed twice at a hidden prompt, or piped in
  list [--json]                     each secret's reference and when it was saved; never a value
  remove NAME|REFERENCE [--for PATH]  forget one (the key goes with the last one)
  ssh NAME|REFERENCE -- ssh|scp ARGS...  run ssh or scp, signing in with that password
  ssh-key [--file PATH]             make your SSH key if you have none (~/.ssh/id_ed25519), and
                                    print its public line

A NAME is written like an environment variable: upper-case letters, digits and underscores, a
letter first (VM140_SSH_PASSWORD); with --for PATH (lower-case words joined by /, servers/vm140)
it is vaultix://local/setup/<PATH>#NAME, without it vaultix://local/setup#NAME. To remove or use
one, its NAME is enough when one secret has it. Exit codes: 0 ok · 64 usage · 65 a reference,
name or value it does not take · 69 the store or its keychain cannot be used now · ssh's own for
`ssh`.";

fn usage(why: &str) -> ExitCode {
    eprintln!("devagotchi secret: {why}\n\n{USAGE}");
    ExitCode::from(64)
}

/// A refusal on stderr, with the exit code its kind has.
fn refused(error: &VaultError) -> ExitCode {
    eprintln!("devagotchi secret: {}", error.message);
    match error.code {
        "vault_name_invalid"
        | "vault_folder_invalid"
        | "vault_reference_invalid"
        | "vault_value_invalid"
        | "vault_not_found"
        | "vault_name_ambiguous" => ExitCode::from(65),
        _ => ExitCode::from(69),
    }
}

/// This computer's source of secrets: the one seam.
fn this_source() -> Result<Arc<dyn SecretSource>, ExitCode> {
    paths::state_dir()
        .map(|state| source::this_computer(&state))
        .ok_or_else(|| usage("no home directory in the environment; set DEVAGOTCHI_STATE_DIR"))
}

/// `NAME` or `REFERENCE`, with `--for PATH`, as the reference it names. A NAME with no PATH,
/// when `kept`, is the one secret of that name, refused when two have it.
fn reference_of(
    given: &str,
    path: Option<&Folder>,
    kept: Option<&dyn SecretSource>,
) -> Result<Reference, VaultError> {
    if given.starts_with(SCHEME) {
        return Reference::parse(given);
    }
    let name = Name::parse(given)?;
    if let (None, Some(source)) = (path, kept) {
        let found = source::named(source, name.as_str())?;
        match found.as_slice() {
            [one] => return Reference::parse(&one.reference),
            [] => {}
            many => {
                let all: Vec<&str> = many.iter().map(|s| s.reference.as_str()).collect();
                return Err(VaultError::new(
                    "vault_name_ambiguous",
                    format!(
                        "{name} is kept in more than one place: say which, {}",
                        all.join(" or ")
                    ),
                ));
            }
        }
    }
    Ok(Reference::setup(path, name))
}

/// The words after a command: its one NAME or REFERENCE, `--for`, and `--stdin`.
struct Said {
    given: Option<String>,
    path: Option<Folder>,
    piped: bool,
}

fn said(words: &[String], takes_stdin: bool) -> Result<Said, ExitCode> {
    let mut out = Said {
        given: None,
        path: None,
        piped: false,
    };
    let mut rest = words.iter();
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--for" => match rest.next().map(|f| Folder::parse(f)) {
                Some(Ok(parsed)) => out.path = Some(parsed),
                Some(Err(error)) => return Err(refused(&error)),
                None => return Err(usage("--for takes a path (servers/vm140)")),
            },
            "--stdin" if takes_stdin => out.piped = true,
            flag if flag.starts_with('-') => {
                return Err(usage(&format!("it does not take {flag}")));
            }
            given if out.given.is_none() => out.given = Some(given.to_string()),
            extra => {
                return Err(usage(&format!(
                    "one NAME or REFERENCE, not also {extra:?}: a value is never an argument"
                )));
            }
        }
    }
    Ok(out)
}

pub fn cli(args: Vec<OsString>) -> ExitCode {
    let words: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    match words.first().map(String::as_str) {
        None | Some("--help" | "-h" | "help") => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some("set") => set(&words[1..]),
        Some("list") => list(&words[1..]),
        Some("remove") => remove(&words[1..]),
        Some("ssh") => ssh(&args[1..]),
        Some("ssh-key") => ssh_key::cli(&words[1..]),
        Some(other) => usage(&format!("unknown command {other:?}")),
    }
}

fn set(words: &[String]) -> ExitCode {
    let said = match said(words, true) {
        Ok(said) => said,
        Err(code) => return code,
    };
    let Some(given) = said.given else {
        return usage("set takes the secret's NAME or REFERENCE");
    };
    let reference = match reference_of(&given, said.path.as_ref(), None) {
        Ok(reference) => reference,
        Err(error) => return refused(&error),
    };
    let Ok(source) = this_source() else {
        return ExitCode::from(64);
    };
    let value = match read_value(reference.name(), said.piped) {
        Ok(value) => value,
        Err(why) => {
            eprintln!("devagotchi secret set: {why}");
            return ExitCode::from(65);
        }
    };
    match source.save(&reference, &value) {
        Ok(saved) => {
            println!("Saved {}.", saved.reference);
            say_key(source.as_ref());
            ExitCode::SUCCESS
        }
        Err(error) => refused(&error),
    }
}

/// The value: piped in (whole, one trailing line end dropped), or typed twice at a hidden prompt.
fn read_value(name: &Name, piped: bool) -> Result<Zeroizing<String>, String> {
    let stdin = std::io::stdin();
    if piped || !stdin.is_terminal() {
        let mut bytes = Zeroizing::new(Vec::new());
        stdin
            .lock()
            .take(MAX_VALUE_BYTES as u64 + 2)
            .read_to_end(&mut bytes)
            .map_err(|error| format!("the value could not be read: {error}"))?;
        let mut text = Zeroizing::new(
            String::from_utf8(bytes.to_vec()).map_err(|_| "the value is not text".to_string())?,
        );
        if text.ends_with('\n') {
            text.pop();
            if text.ends_with('\r') {
                text.pop();
            }
        }
        return Ok(text);
    }
    let first = Zeroizing::new(
        rpassword::prompt_password(format!("Type the value of {name} (it is not shown): "))
            .map_err(|error| format!("the prompt could not be read: {error}"))?,
    );
    let again = Zeroizing::new(
        rpassword::prompt_password("Type it again: ")
            .map_err(|error| format!("the prompt could not be read: {error}"))?,
    );
    if first.as_str() != again.as_str() {
        return Err("the two did not match: nothing was saved".to_string());
    }
    Ok(first)
}

/// Where the secrets and their key are, in words.
fn say_key(source: &dyn SecretSource) {
    match source.place() {
        Ok(place) => println!("Kept in {}; its key {}.", place.dir, place.key_words()),
        Err(error) => eprintln!("devagotchi secret: {}", error.message),
    }
}

fn list(words: &[String]) -> ExitCode {
    let json = match words {
        [] => false,
        [flag] if flag == "--json" => true,
        _ => return usage("list takes only --json"),
    };
    let Ok(source) = this_source() else {
        return ExitCode::from(64);
    };
    let (kept, place) = match (source.list(), source.place()) {
        (Ok(kept), Ok(place)) => (kept, place),
        (Err(error), _) | (_, Err(error)) => return refused(&error),
    };
    if json {
        let answer = serde_json::json!({ "kept_in": place, "secrets": kept });
        println!(
            "{}",
            serde_json::to_string_pretty(&answer).expect("serializes")
        );
        return ExitCode::SUCCESS;
    }
    say_key(source.as_ref());
    if kept.is_empty() {
        println!("Nothing is kept yet. Save a secret with: devagotchi secret set NAME --for PATH");
    }
    for secret in &kept {
        match &secret.damaged {
            None => println!(
                "  {}  saved {}",
                secret.reference,
                source::when(secret.saved_at)
            ),
            Some(why) => println!("  {}  does not open: {why}", secret.reference),
        }
    }
    ExitCode::SUCCESS
}

fn remove(words: &[String]) -> ExitCode {
    let said = match said(words, false) {
        Ok(said) => said,
        Err(code) => return code,
    };
    let Some(given) = said.given else {
        return usage("remove takes one NAME or REFERENCE");
    };
    let Ok(source) = this_source() else {
        return ExitCode::from(64);
    };
    let gone = reference_of(&given, said.path.as_ref(), Some(source.as_ref()))
        .and_then(|reference| source.remove(&reference));
    match gone {
        Ok(gone) => {
            println!("Removed {}.", gone.reference);
            ExitCode::SUCCESS
        }
        Err(error) => refused(&error),
    }
}

/// `secret ssh NAME|REFERENCE -- PROGRAM ARGS...`: the setup run's way to sign in with a saved
/// password.
fn ssh(args: &[OsString]) -> ExitCode {
    let Some(given) = args.first().map(|a| a.to_string_lossy().into_owned()) else {
        return usage("ssh takes NAME|REFERENCE -- ssh|scp ARGS...");
    };
    if args.get(1).is_none_or(|dashes| dashes != "--") || args.len() < 3 {
        return usage("ssh takes NAME|REFERENCE -- ssh|scp ARGS...");
    }
    let (program, rest) = (&args[2], &args[3..]);
    if !askpass::signs_in(program) {
        return usage(
            "ssh runs only ssh or scp: a saved password is handed only to OpenSSH's own askpass",
        );
    }
    let Ok(source) = this_source() else {
        return ExitCode::from(64);
    };
    let value = reference_of(&given, None, Some(source.as_ref()))
        .and_then(|reference| source.open(&reference));
    let value = match value {
        Ok(value) => value,
        Err(error) => return refused(&error),
    };
    let helper = match std::env::current_exe() {
        Ok(helper) => helper,
        Err(error) => {
            eprintln!(
                "devagotchi secret ssh: cannot find this binary to be ssh's askpass: {error}"
            );
            return ExitCode::from(69);
        }
    };
    match askpass::run(&helper, program, rest, value) {
        Ok(code) => ExitCode::from(u8::try_from(code).unwrap_or(255)),
        Err(error) => {
            eprintln!(
                "devagotchi secret ssh: {} could not be run: {error}",
                program.to_string_lossy()
            );
            ExitCode::from(255)
        }
    }
}

/// ssh ran this binary as its askpass, with `prompt` and the channel in [`askpass::ENV`]: print
/// the channel's answer for ssh to read, and nothing else.
pub fn askpass(prompt: &str, channel: &str) -> ExitCode {
    match askpass::ask(channel, prompt) {
        Ok(value) => {
            let mut out = std::io::stdout().lock();
            let written = out
                .write_all(value.as_bytes())
                .and_then(|()| out.write_all(b"\n"))
                .and_then(|()| out.flush());
            if written.is_err() {
                return ExitCode::from(1);
            }
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("devagotchi (askpass): {why}");
            ExitCode::from(1)
        }
    }
}
