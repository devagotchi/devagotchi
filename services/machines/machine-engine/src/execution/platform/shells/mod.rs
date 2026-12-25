//! The shells a `command` line runs in, by name (`StartInput::shell`, broker.json's
//! `default_shell`): each OS's table, where each shell is found, and how a line is handed to
//! it. Pure logic over an environment lookup and an "is an executable file" check, so every
//! OS's table builds and is tested on every OS; the functions at the end read this machine.
//!
//! - Windows: `powershell` (Windows PowerShell 5.1 from System32), `pwsh` (PowerShell 7),
//!   `cmd` and `bash` (Git for Windows' bash, never WSL's). Both PowerShells get the line as
//!   `-EncodedCommand` (UTF-16LE, base64), so no quoting layer can change it; cmd gets it
//!   verbatim after `/d /s /c` ([`Launch::raw_tail`]), since the C runtime's quoting would
//!   change what cmd reads; bash gets `-c <line>`.
//! - Linux and macOS: `bash`, `zsh`, `sh`, `dash`, `ksh` and `fish`, each an executable file
//!   in `/bin`, `/usr/bin`, `/usr/local/bin`, `/opt/homebrew/bin` or on `PATH`, run as
//!   `<shell> -c <line>`.
//!
//! With no shell named, a line runs in the machine's `default_shell`, else this OS's default:
//! on Windows PowerShell from System32, or Git Bash for a line that runs a shell script
//! ([`super::git_bash`]); elsewhere the account's `$SHELL` when it is of the Bourne family,
//! else bash, else `/bin/sh`.

use super::git_bash;
use devagotchi_contracts::{BridgeError, BridgeResult};

/// Windows' shells, in the order get_config lists them.
pub(crate) const WINDOWS: [&str; 4] = ["powershell", "pwsh", "cmd", "bash"];
/// Linux's and macOS's shells, in the order get_config lists them.
pub(crate) const POSIX: [&str; 6] = ["bash", "zsh", "sh", "dash", "ksh", "fish"];
/// Where Linux and macOS keep their shells, looked in before `PATH`.
const POSIX_DIRS: [&str; 4] = ["/bin", "/usr/bin", "/usr/local/bin", "/opt/homebrew/bin"];
/// The shells `$SHELL` may name for the POSIX default: the Bourne family, which reads a line
/// the way the broker's own rewrites write it (`launch::line`).
const BOURNE: [&str; 5] = ["bash", "zsh", "sh", "dash", "ksh"];
/// What PowerShell runs first: with its output redirected, progress records would otherwise
/// reach stderr as `#< CLIXML` serialization around the command's real output.
const QUIET_PROGRESS: &str = "$ProgressPreference='SilentlyContinue';";
/// Both PowerShells' arguments before the encoded line.
const POWERSHELL_ARGS: [&str; 6] = [
    "-NoLogo",
    "-NoProfile",
    "-NonInteractive",
    "-ExecutionPolicy",
    "Bypass",
    "-EncodedCommand",
];

/// A shell chosen for one line: its name from the table, and the program that is it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Shell {
    pub(crate) name: &'static str,
    pub(crate) program: String,
}

/// How one line runs: the program, its arguments and, for cmd only, the line appended to the
/// command line exactly as written (never quoted as an argument).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Launch {
    pub(crate) name: &'static str,
    pub(crate) program: String,
    pub(crate) args: Vec<String>,
    pub(crate) raw_tail: Option<String>,
}

/// One OS's shells: Windows', or Linux's and macOS's. Only this OS's is used outside tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Family {
    #[cfg_attr(not(windows), allow(dead_code))]
    Windows,
    #[cfg_attr(windows, allow(dead_code))]
    Posix,
}

impl Family {
    #[cfg(windows)]
    pub(crate) const HERE: Self = Self::Windows;
    #[cfg(not(windows))]
    pub(crate) const HERE: Self = Self::Posix;

    /// Every shell name this OS has, in table order.
    pub(crate) fn names(self) -> &'static [&'static str] {
        match self {
            Self::Windows => &WINDOWS,
            Self::Posix => &POSIX,
        }
    }

    /// `name` as the table spells it (ASCII case ignored), or `None` for no shell of this OS.
    pub(crate) fn known(self, name: &str) -> Option<&'static str> {
        let name = name.trim();
        self.names()
            .iter()
            .copied()
            .find(|known| known.eq_ignore_ascii_case(name))
    }

    /// Where the shell `name` (a table name) is, on a machine whose environment is `env` and
    /// where `is_file` says whether a path is an executable file.
    pub(crate) fn find(
        self,
        name: &str,
        env: &impl Fn(&str) -> Option<String>,
        is_file: &impl Fn(&str) -> bool,
    ) -> Option<String> {
        match self {
            Self::Windows => windows_find(name, env, is_file),
            Self::Posix => posix_find(name, env, is_file),
        }
    }

    /// The shells this machine has, in table order.
    pub(crate) fn available(
        self,
        env: &impl Fn(&str) -> Option<String>,
        is_file: &impl Fn(&str) -> bool,
    ) -> Vec<&'static str> {
        self.names()
            .iter()
            .copied()
            .filter(|name| self.find(name, env, is_file).is_some())
            .collect()
    }

    /// The shell `line` runs in and the line to give it: `chosen` (the request's `shell`, else
    /// the machine's `default_shell`) when there is one, else this OS's default for `line`.
    /// An unknown name is `invalid_request`; a known one this machine lacks is
    /// `shell_unavailable`, naming the shells it has.
    pub(crate) fn pick(
        self,
        chosen: Option<&str>,
        line: &str,
        env: &impl Fn(&str) -> Option<String>,
        is_file: &impl Fn(&str) -> bool,
    ) -> BridgeResult<(Shell, String)> {
        let Some(chosen) = chosen else {
            return self.default_for(line, env, is_file);
        };
        let name = self.known(chosen).ok_or_else(|| self.unknown(chosen))?;
        let program = self
            .find(name, env, is_file)
            .ok_or_else(|| self.unavailable(name, &self.available(env, is_file)))?;
        Ok((Shell { name, program }, line.to_owned()))
    }

    /// This OS's default for `line`, as before shells could be named.
    fn default_for(
        self,
        line: &str,
        env: &impl Fn(&str) -> Option<String>,
        is_file: &impl Fn(&str) -> bool,
    ) -> BridgeResult<(Shell, String)> {
        match self {
            Self::Windows => match git_bash::bash_line(line) {
                Some(bash_line) => {
                    let program = git_bash::find_bash(env, is_file).ok_or_else(|| {
                        BridgeError::new("shell_unavailable", git_bash::NO_GIT_BASH)
                    })?;
                    Ok((
                        Shell {
                            name: "bash",
                            program,
                        },
                        bash_line,
                    ))
                }
                None => Ok((
                    Shell {
                        name: "powershell",
                        program: windows_powershell(env),
                    },
                    line.to_owned(),
                )),
            },
            Self::Posix => Ok((posix_default(env, is_file), line.to_owned())),
        }
    }

    /// The name a `command` with no `shell` runs in when the machine sets no default (on
    /// Windows a line that runs a shell script still goes to Git Bash).
    pub(crate) fn default_name(
        self,
        env: &impl Fn(&str) -> Option<String>,
        is_file: &impl Fn(&str) -> bool,
    ) -> &'static str {
        match self {
            Self::Windows => "powershell",
            Self::Posix => posix_default(env, is_file).name,
        }
    }

    /// Whether the broker's interpreter rewrite of a line (`launch::line`, which writes
    /// PowerShell on Windows and POSIX sh elsewhere) speaks this shell's language. cmd and Git
    /// Bash on Windows get the line exactly as written.
    pub(crate) fn rewrites(self, name: &str) -> bool {
        match self {
            Self::Windows => matches!(name, "powershell" | "pwsh"),
            Self::Posix => true,
        }
    }

    /// How `line` runs in `shell`.
    pub(crate) fn launch(self, shell: Shell, line: &str) -> Launch {
        let (args, raw_tail) = match (self, shell.name) {
            (Self::Windows, "powershell" | "pwsh") => (powershell_args(line), None),
            // `/s`: cmd strips the first and the last quote and runs what is between as typed.
            (Self::Windows, "cmd") => (
                ["/d", "/s", "/c"].map(str::to_owned).to_vec(),
                Some(format!("\"{line}\"")),
            ),
            _ => (vec!["-c".to_owned(), line.to_owned()], None),
        };
        Launch {
            name: shell.name,
            program: shell.program,
            args,
            raw_tail,
        }
    }

    fn unknown(self, chosen: &str) -> BridgeError {
        BridgeError::new(
            "invalid_request",
            format!(
                "shell {chosen:?} is not a shell of this machine's OS: name one of {} (get_config lists the ones installed here)",
                self.names().join(", ")
            ),
        )
    }

    fn unavailable(self, name: &str, have: &[&str]) -> BridgeError {
        let hint = if self == Self::Windows && name == "bash" {
            " Install Git for Windows (winget install --id Git.Git -e) for bash."
        } else {
            ""
        };
        BridgeError::new(
            "shell_unavailable",
            format!(
                "{name} is not installed on this machine; it has {}.{hint}",
                if have.is_empty() {
                    "none of them".to_owned()
                } else {
                    have.join(", ")
                }
            ),
        )
    }
}

/// `-NoLogo ... -EncodedCommand <line>`, the line's progress records silenced first.
fn powershell_args(line: &str) -> Vec<String> {
    use base64::Engine as _;
    let line = format!("{QUIET_PROGRESS}{line}");
    let utf16: Vec<u8> = line.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let encoded = base64::engine::general_purpose::STANDARD.encode(utf16);
    POWERSHELL_ARGS
        .into_iter()
        .map(str::to_owned)
        .chain(std::iter::once(encoded))
        .collect()
}

/// `%SystemRoot%` (or `C:\Windows`) joined with `tail`.
fn system_root(env: &impl Fn(&str) -> Option<String>, tail: &str) -> String {
    let root = env("SystemRoot")
        .filter(|root| !root.trim().is_empty())
        .unwrap_or_else(|| r"C:\Windows".to_owned());
    format!("{}\\{tail}", root.trim_end_matches(['\\', '/']))
}

/// Windows PowerShell 5.1, which every Windows has in System32.
fn windows_powershell(env: &impl Fn(&str) -> Option<String>) -> String {
    system_root(env, r"System32\WindowsPowerShell\v1.0\powershell.exe")
}

fn windows_find(
    name: &str,
    env: &impl Fn(&str) -> Option<String>,
    is_file: &impl Fn(&str) -> bool,
) -> Option<String> {
    let found = |path: String| is_file(&path).then_some(path);
    match name {
        "powershell" => found(windows_powershell(env)),
        "cmd" => found(system_root(env, r"System32\cmd.exe")),
        "pwsh" => {
            let path_var = env("PATH").or_else(|| env("Path")).unwrap_or_default();
            path_var
                .split(';')
                .map(|dir| dir.trim().trim_matches('"').trim_end_matches(['\\', '/']))
                .filter(|dir| !dir.is_empty())
                .find_map(|dir| found(format!("{dir}\\pwsh.exe")))
                .or_else(|| {
                    env("ProgramFiles")
                        .filter(|base| !base.trim().is_empty())
                        .and_then(|base| {
                            found(format!(
                                "{}\\PowerShell\\7\\pwsh.exe",
                                base.trim_end_matches(['\\', '/'])
                            ))
                        })
                })
        }
        "bash" => git_bash::find_bash(env, is_file),
        _ => None,
    }
}

fn posix_find(
    name: &str,
    env: &impl Fn(&str) -> Option<String>,
    is_file: &impl Fn(&str) -> bool,
) -> Option<String> {
    if !POSIX.contains(&name) {
        return None;
    }
    let path_var = env("PATH").unwrap_or_default();
    POSIX_DIRS
        .into_iter()
        .chain(path_var.split(':'))
        .map(|dir| dir.trim_end_matches('/'))
        .filter(|dir| dir.starts_with('/'))
        .map(|dir| format!("{dir}/{name}"))
        .find(|path| is_file(path))
}

/// The POSIX default: the account's `$SHELL` when it is an absolute path to an executable of
/// the Bourne family (never `nologin` or `false`, a service account's), else `/bin/bash`, else
/// `/bin/sh`.
fn posix_default(env: &impl Fn(&str) -> Option<String>, is_file: &impl Fn(&str) -> bool) -> Shell {
    let bourne = |path: &str| {
        let name = path.rsplit('/').next().unwrap_or_default();
        BOURNE
            .iter()
            .copied()
            .find(|known| *known == name)
            .filter(|_| path.starts_with('/') && is_file(path))
    };
    env("SHELL")
        .and_then(|path| {
            bourne(&path).map(|name| Shell {
                name,
                program: path,
            })
        })
        .or_else(|| {
            bourne("/bin/bash").map(|name| Shell {
                name,
                program: "/bin/bash".to_owned(),
            })
        })
        .unwrap_or_else(|| Shell {
            name: "sh",
            program: "/bin/sh".to_owned(),
        })
}

/// This machine's environment, as the lookups above read it.
fn env_here(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// Whether `path` is a file this machine runs directly (`super::is_directly_executable`). On
/// Windows a Store app's alias (PowerShell 7 from the Store) is a reparse point `metadata`
/// cannot follow; its own entry says it is a file, and CreateProcess runs it.
fn executable_here(path: &str) -> bool {
    let path = std::path::Path::new(path);
    std::fs::metadata(path)
        .or_else(|_| std::fs::symlink_metadata(path))
        .is_ok_and(|metadata| super::is_directly_executable(path, &metadata))
}

/// The shells this machine has, in table order.
pub(crate) fn here() -> Vec<&'static str> {
    Family::HERE.available(&env_here, &executable_here)
}

/// `name` as this OS's table spells it, or `None`.
pub(crate) fn known(name: &str) -> Option<&'static str> {
    Family::HERE.known(name)
}

/// This OS's shell names, for a message.
pub(crate) fn names() -> &'static [&'static str] {
    Family::HERE.names()
}

/// The shell a `command` runs in on this machine and how: `chosen` (the request's `shell`,
/// else the machine's `default_shell`), else this OS's default. `rewrite` is the broker's
/// interpreter rewrite of a line (`launch::line::route`), applied only when the shell speaks
/// the language it writes; its sentence saying why comes back beside the launch.
pub(crate) fn launch_here(
    chosen: Option<&str>,
    line: &str,
    rewrite: impl FnOnce(&str) -> BridgeResult<Option<(String, String)>>,
) -> BridgeResult<(Launch, Option<String>)> {
    let family = Family::HERE;
    let (shell, line) = family.pick(chosen, line, &env_here, &executable_here)?;
    let rewritten = if family.rewrites(shell.name) {
        rewrite(&line)?
    } else {
        None
    };
    let (line, how) = match rewritten {
        Some((line, how)) => (line, Some(how)),
        None => (line, None),
    };
    Ok((family.launch(shell, &line), how))
}

/// The shell a `command` with no `shell` runs in now on this machine.
pub(crate) fn default_here(machine_default: Option<&'static str>) -> &'static str {
    machine_default.unwrap_or_else(|| Family::HERE.default_name(&env_here, &executable_here))
}

/// `name` as this OS's table spells it, when this machine has that shell: what
/// `default_shell` may be set to. The refusals are `pick`'s.
pub(crate) fn installed_here(name: &str) -> BridgeResult<&'static str> {
    let family = Family::HERE;
    let known = family.known(name).ok_or_else(|| family.unknown(name))?;
    match family.find(known, &env_here, &executable_here) {
        Some(_) => Ok(known),
        None => Err(family.unavailable(known, &here())),
    }
}

#[cfg(test)]
mod tests;
