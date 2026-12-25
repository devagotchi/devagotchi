//! Every OS's shell table on every OS: names, where each is found, which one a line runs in,
//! and what it is given. The real shells run in the broker tests (`broker/tests/shells.rs`).

use super::*;
use std::collections::HashMap;

/// A machine: its environment and its executable files.
struct Machine {
    env: HashMap<String, String>,
    files: Vec<String>,
}

impl Machine {
    fn new(env: &[(&str, &str)], files: &[&str]) -> Self {
        Self {
            env: env
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            files: files.iter().map(|f| f.to_string()).collect(),
        }
    }

    fn env(&self) -> impl Fn(&str) -> Option<String> + '_ {
        |name| self.env.get(name).cloned()
    }

    fn is_file(&self) -> impl Fn(&str) -> bool + '_ {
        |path| self.files.iter().any(|file| file == path)
    }

    fn find(&self, family: Family, name: &str) -> Option<String> {
        family.find(name, &self.env(), &self.is_file())
    }

    fn available(&self, family: Family) -> Vec<&'static str> {
        family.available(&self.env(), &self.is_file())
    }

    fn pick(
        &self,
        family: Family,
        chosen: Option<&str>,
        line: &str,
    ) -> BridgeResult<(Shell, String)> {
        family.pick(chosen, line, &self.env(), &self.is_file())
    }
}

const POWERSHELL: &str = r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe";
const CMD: &str = r"C:\Windows\System32\cmd.exe";
const PWSH_PATH: &str = r"D:\tools\pwsh\pwsh.exe";
const PWSH_PF: &str = r"C:\Program Files\PowerShell\7\pwsh.exe";
const GIT_BASH: &str = r"C:\Program Files\Git\bin\bash.exe";

fn windows(files: &[&str]) -> Machine {
    Machine::new(
        &[
            ("SystemRoot", r"C:\Windows"),
            ("ProgramFiles", r"C:\Program Files"),
            ("PATH", r"C:\Windows\System32;D:\tools\pwsh\"),
        ],
        files,
    )
}

fn decoded(args: &[String]) -> String {
    use base64::Engine as _;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(args.last().unwrap())
        .unwrap();
    let units: Vec<u16> = bytes
        .chunks(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    String::from_utf16(&units).unwrap()
}

#[test]
fn each_os_names_its_own_shells_in_one_order() {
    assert_eq!(
        Family::Windows.names(),
        ["powershell", "pwsh", "cmd", "bash"]
    );
    assert_eq!(
        Family::Posix.names(),
        ["bash", "zsh", "sh", "dash", "ksh", "fish"]
    );
    assert_eq!(Family::Windows.known("PowerShell"), Some("powershell"));
    assert_eq!(Family::Windows.known(" cmd "), Some("cmd"));
    assert_eq!(Family::Windows.known("zsh"), None);
    assert_eq!(Family::Posix.known("ZSH"), Some("zsh"));
    assert_eq!(Family::Posix.known("cmd"), None);
    assert_eq!(
        Family::Posix.known("/bin/bash"),
        None,
        "a name, never a path"
    );
}

#[test]
fn windows_finds_each_shell_where_it_is_installed() {
    let every = windows(&[POWERSHELL, CMD, PWSH_PATH, PWSH_PF, GIT_BASH]);
    assert_eq!(
        every.find(Family::Windows, "powershell").as_deref(),
        Some(POWERSHELL)
    );
    assert_eq!(every.find(Family::Windows, "cmd").as_deref(), Some(CMD));
    // pwsh.exe on PATH first, then PowerShell 7's own folder.
    assert_eq!(
        every.find(Family::Windows, "pwsh").as_deref(),
        Some(PWSH_PATH)
    );
    let installed = windows(&[POWERSHELL, CMD, PWSH_PF]);
    assert_eq!(
        installed.find(Family::Windows, "pwsh").as_deref(),
        Some(PWSH_PF)
    );
    assert_eq!(
        every.find(Family::Windows, "bash").as_deref(),
        Some(GIT_BASH)
    );
    assert_eq!(every.find(Family::Windows, "zsh"), None);
    assert_eq!(
        every.available(Family::Windows),
        ["powershell", "pwsh", "cmd", "bash"]
    );
    let plain = windows(&[POWERSHELL, CMD]);
    assert_eq!(plain.available(Family::Windows), ["powershell", "cmd"]);
    // Without SystemRoot, Windows' own folder.
    let bare = Machine::new(&[], &[CMD]);
    assert_eq!(bare.find(Family::Windows, "cmd").as_deref(), Some(CMD));
}

#[test]
fn a_windows_line_runs_in_the_shell_named_or_the_default() {
    let machine = windows(&[POWERSHELL, CMD, GIT_BASH]);
    let (shell, line) = machine
        .pick(Family::Windows, None, "Get-ChildItem")
        .unwrap();
    assert_eq!(
        (shell.name, shell.program.as_str()),
        ("powershell", POWERSHELL)
    );
    assert_eq!(line, "Get-ChildItem");
    // The default sends a line that runs a shell script to Git Bash, as before.
    let (shell, line) = machine
        .pick(Family::Windows, None, "./check.sh --all")
        .unwrap();
    assert_eq!((shell.name, shell.program.as_str()), ("bash", GIT_BASH));
    assert_eq!(line, r#""$BASH" ./check.sh --all"#);
    // A shell named takes the line as written, a script line included.
    let (shell, line) = machine
        .pick(Family::Windows, Some("CMD"), "./check.sh")
        .unwrap();
    assert_eq!((shell.name, shell.program.as_str()), ("cmd", CMD));
    assert_eq!(line, "./check.sh");
    let (shell, line) = machine
        .pick(Family::Windows, Some("bash"), "echo $BASH_VERSION")
        .unwrap();
    assert_eq!((shell.name, line.as_str()), ("bash", "echo $BASH_VERSION"));
}

#[test]
fn an_unknown_or_missing_shell_is_refused_with_what_there_is() {
    let machine = windows(&[POWERSHELL, CMD]);
    let unknown = machine.pick(Family::Windows, Some("zsh"), "x").unwrap_err();
    assert_eq!(unknown.code, "invalid_request");
    assert!(
        unknown.message.contains("powershell, pwsh, cmd, bash"),
        "{unknown:?}"
    );
    let missing = machine
        .pick(Family::Windows, Some("pwsh"), "x")
        .unwrap_err();
    assert_eq!(missing.code, "shell_unavailable");
    assert!(missing.message.contains("powershell, cmd"), "{missing:?}");
    let no_git = machine
        .pick(Family::Windows, Some("bash"), "x")
        .unwrap_err();
    assert_eq!(no_git.code, "shell_unavailable");
    assert!(no_git.message.contains("Git for Windows"), "{no_git:?}");
    // The default's script line without Git Bash fails as it always did.
    let default = machine.pick(Family::Windows, None, "a.sh").unwrap_err();
    assert_eq!(
        (default.code.as_str(), default.message.as_str()),
        ("shell_unavailable", git_bash::NO_GIT_BASH)
    );
    let posix = Machine::new(&[("PATH", "/usr/bin")], &["/bin/sh"]);
    let missing = posix.pick(Family::Posix, Some("fish"), "x").unwrap_err();
    assert_eq!(missing.code, "shell_unavailable");
    assert!(missing.message.contains("it has sh."), "{missing:?}");
    let unknown = posix
        .pick(Family::Posix, Some("powershell"), "x")
        .unwrap_err();
    assert_eq!(unknown.code, "invalid_request");
    assert!(unknown.message.contains("bash, zsh, sh, dash, ksh, fish"));
}

#[test]
fn posix_finds_a_shell_in_the_usual_folders_then_on_path() {
    let path = [("PATH", "relative/bin:/home/me/.local/bin/:/nix/bin")];
    let machine = Machine::new(
        &path,
        &[
            "/bin/sh",
            "/usr/bin/zsh",
            "/usr/local/bin/fish",
            "/opt/homebrew/bin/bash",
            "/home/me/.local/bin/ksh",
            "/nix/bin/dash",
            "relative/bin/zsh",
        ],
    );
    assert_eq!(
        machine.find(Family::Posix, "sh").as_deref(),
        Some("/bin/sh")
    );
    assert_eq!(
        machine.find(Family::Posix, "zsh").as_deref(),
        Some("/usr/bin/zsh")
    );
    assert_eq!(
        machine.find(Family::Posix, "fish").as_deref(),
        Some("/usr/local/bin/fish")
    );
    assert_eq!(
        machine.find(Family::Posix, "bash").as_deref(),
        Some("/opt/homebrew/bin/bash")
    );
    assert_eq!(
        machine.find(Family::Posix, "ksh").as_deref(),
        Some("/home/me/.local/bin/ksh")
    );
    assert_eq!(
        machine.find(Family::Posix, "dash").as_deref(),
        Some("/nix/bin/dash")
    );
    assert_eq!(
        machine.find(Family::Posix, "csh"),
        None,
        "not a shell of the table"
    );
    assert_eq!(
        machine.available(Family::Posix),
        ["bash", "zsh", "sh", "dash", "ksh", "fish"]
    );
    // The usual folders come before PATH.
    let both = Machine::new(&[("PATH", "/opt/bin")], &["/opt/bin/bash", "/usr/bin/bash"]);
    assert_eq!(
        both.find(Family::Posix, "bash").as_deref(),
        Some("/usr/bin/bash")
    );
}

#[test]
fn the_posix_default_is_the_accounts_bourne_shell_else_bash_else_sh() {
    let files = ["/bin/bash", "/bin/sh", "/usr/bin/zsh", "/usr/bin/fish"];
    let with_shell = |shell: &str, files: &[&str]| {
        let machine = Machine::new(&[("SHELL", shell)], files);
        let (shell, line) = machine.pick(Family::Posix, None, "echo hi").unwrap();
        assert_eq!(line, "echo hi");
        assert_eq!(
            Family::Posix.default_name(&machine.env(), &machine.is_file()),
            shell.name
        );
        (shell.name, shell.program)
    };
    assert_eq!(
        with_shell("/usr/bin/zsh", &files),
        ("zsh", "/usr/bin/zsh".into())
    );
    // fish reads a line otherwise; a service account's nologin runs nothing.
    assert_eq!(
        with_shell("/usr/bin/fish", &files),
        ("bash", "/bin/bash".into())
    );
    assert_eq!(
        with_shell("/usr/sbin/nologin", &files),
        ("bash", "/bin/bash".into())
    );
    assert_eq!(with_shell("zsh", &files), ("bash", "/bin/bash".into()));
    assert_eq!(
        with_shell("/usr/bin/zsh", &["/bin/sh"]),
        ("sh", "/bin/sh".into())
    );
}

#[test]
fn each_shell_is_handed_the_line_its_own_way() {
    let line = r#"echo "a b" & echo %OS%"#;
    let shell = |name: &'static str| Shell {
        name,
        program: format!("{name}.exe"),
    };
    for name in ["powershell", "pwsh"] {
        let launch = Family::Windows.launch(shell(name), "Write-Output 'é'");
        assert_eq!(launch.args[..6], POWERSHELL_ARGS.map(str::to_owned));
        assert_eq!(
            decoded(&launch.args),
            "$ProgressPreference='SilentlyContinue';Write-Output 'é'"
        );
        assert_eq!(launch.raw_tail, None);
    }
    // cmd: the line is not an argument but the end of the command line, as typed.
    let cmd = Family::Windows.launch(shell("cmd"), line);
    assert_eq!(cmd.args, ["/d", "/s", "/c"]);
    assert_eq!(cmd.raw_tail.as_deref(), Some(r#""echo "a b" & echo %OS%""#));
    assert_eq!(cmd.program, "cmd.exe");
    let bash = Family::Windows.launch(shell("bash"), line);
    assert_eq!(bash.args, ["-c", line]);
    assert_eq!(bash.raw_tail, None);
    for name in POSIX {
        let launch = Family::Posix.launch(shell(name), line);
        assert_eq!(
            (launch.name, launch.args.as_slice()),
            (name, &["-c".to_owned(), line.to_owned()][..])
        );
        assert_eq!(launch.raw_tail, None);
    }
}

#[test]
fn only_a_shell_that_speaks_the_rewrites_language_gets_them() {
    assert!(Family::Windows.rewrites("powershell"));
    assert!(Family::Windows.rewrites("pwsh"));
    assert!(!Family::Windows.rewrites("cmd"));
    assert!(!Family::Windows.rewrites("bash"));
    assert!(POSIX.iter().all(|name| Family::Posix.rewrites(name)));
    assert_eq!(
        Family::Windows.default_name(&|_: &str| None, &|_: &str| false),
        "powershell"
    );
}

/// This machine's own table: what `here` lists exists, and the default is one of this OS's.
#[test]
fn this_machine_lists_shells_it_has() {
    let listed = here();
    assert!(!listed.is_empty(), "every machine has a shell");
    for name in &listed {
        assert!(names().contains(name));
    }
    assert!(names().contains(&default_here(None)));
    assert_eq!(default_here(Some("sh")), "sh");
    #[cfg(windows)]
    assert!(
        listed.starts_with(&["powershell"]) && listed.contains(&"cmd"),
        "{listed:?}"
    );
    #[cfg(not(windows))]
    assert!(listed.contains(&"sh"), "{listed:?}");
}
