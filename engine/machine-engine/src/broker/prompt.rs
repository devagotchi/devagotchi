//! Whether an interactive operation waits at a prompt (`InteractiveView::awaiting_input`): its
//! output ends in a prompt this table knows, and nothing more came for [`PROMPT_QUIET`]. A
//! program that prints a prompt and goes on printing is not waiting; one whose last line only
//! looks like a prompt and then stays quiet may be reported as waiting, which is why the
//! patterns ask for a prompt's whole shape, not a bare `>`.
//!
//! The prompts are data ([`PROMPTS`]), each with the lines it must and must not match in the
//! tests below. Only the end of the output is read ([`TAIL_CHARS`]), with terminal escapes
//! removed, so a long output costs no more than a short one.

use super::*;
use regex::Regex;
use std::sync::LazyLock;

/// How long a program must have been quiet after a prompt before it counts as waiting.
pub(super) const PROMPT_QUIET: Duration = Duration::from_millis(500);
/// How much of the end of the output is read.
const TAIL_CHARS: usize = 4096;
/// Longest prompt line an answer shows.
const SHOWN_CHARS: usize = 120;

/// One kind of prompt: what it is (named as the tests name it), and the pattern the output's
/// last line matches when the program waits at it.
pub(super) struct Prompt {
    #[cfg(test)]
    pub(super) name: &'static str,
    pub(super) pattern: &'static str,
}

/// Every prompt the broker knows. A REPL's own prompts count only on a line of their own (a
/// `... ` inside pytest's output is not one); a shell's at the end of its line, after the
/// user and directory it shows.
pub(super) const PROMPTS: [Prompt; 8] = [
    Prompt {
        // Python's `>>> ` and `... `, node's and a shell's continuation `> `, PowerShell's
        // `>> `, R's `+ `, alone on the line (several, from a REPL that read several lines).
        #[cfg(test)]
        name: "repl",
        pattern: r"^(?:>>> |\.\.\. |>> |> |\+ )+$",
    },
    Prompt {
        // Python's prompt after output that did not end its line (`done>>> `).
        #[cfg(test)]
        name: "python",
        pattern: r">>> $",
    },
    Prompt {
        // A POSIX shell: `$ ` or `# ` right after the prompt's text (`user@host:~$ `,
        // `bash-5.2# `), or alone; zsh's `% ` after a space (`~ % `), never `50% `.
        #[cfg(test)]
        name: "shell",
        pattern: r"(?:^|\S)[$#] $|(?:^|\s)% $",
    },
    Prompt {
        // PowerShell: `PS ` and a location (a drive, a provider or a path), then `> `
        // (`>> ` nested or in the debugger).
        #[cfg(test)]
        name: "powershell",
        pattern: r"PS [^<>|\n]*[\\/:][^<>|\n]*>>? $",
    },
    Prompt {
        // cmd.exe: the whole line is a drive path and `>`.
        #[cfg(test)]
        name: "cmd",
        pattern: r#"^[A-Za-z]:\\[^<>|"*?\n]*>$"#,
    },
    Prompt {
        // A yes/no question: `[y/N]`, `[Y/n]`, `(yes/no)`, `(y/n)`, `[y/n/q]`, at the end.
        #[cfg(test)]
        name: "yes_no",
        pattern: r"(?i)[\[(](?:y/n|yes/no)(?:/[a-z])*[\])][ :?]*$",
    },
    Prompt {
        // A secret asked for: `Password:`, `[sudo] password for me: `, `Enter passphrase
        // for key '/k': `, `PIN: `.
        #[cfg(test)]
        name: "secret",
        pattern: r"(?i)(?:password|passphrase|\bpin)(?: for [^:]*)?: ?$",
    },
    Prompt {
        // A database or REPL that names itself: `mysql> `, `sqlite> `, `julia> `,
        // `redis> `, `postgres=# `, `irb(main):001:0> `.
        #[cfg(test)]
        name: "named",
        pattern: r"^(?:[a-z][\w.-]*|irb\([^)]*\)(?::\d+)+)(?:=[#>]|[>#]) $",
    },
];

static COMPILED: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    PROMPTS
        .iter()
        .map(|prompt| Regex::new(prompt.pattern).expect("every prompt pattern compiles (tested)"))
        .collect()
});

/// Terminal escapes: a cursor move to a row is a line break; any other control sequence,
/// title (OSC) or single escape is dropped.
static ESCAPES: LazyLock<(Regex, Regex)> = LazyLock::new(|| {
    (
        Regex::new(r"\x1b\[\d*(?:;\d*)?[Hf]").expect("compiles"),
        Regex::new(r"\x1b\[[0-?]*[ -/]*[@-~]|\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)|\x1b[@-Z\\-_]")
            .expect("compiles"),
    )
});

/// `output` as a person reads it: terminal escapes removed, a cursor move a line break, and a
/// carriage return the end of a line.
pub(super) fn plain(output: &str) -> String {
    let (rows, escapes) = &*ESCAPES;
    let text = rows.replace_all(output, "\n");
    escapes
        .replace_all(&text, "")
        .replace("\r\n", "\n")
        .replace('\r', "\n")
}

/// The prompt `output` ends at, as its line, when it ends at one: `None` otherwise.
pub(super) fn waiting_at(output: &str) -> Option<String> {
    let start = output
        .char_indices()
        .rev()
        .nth(TAIL_CHARS)
        .map_or(0, |(at, _)| at);
    let (rows, escapes) = &*ESCAPES;
    let text = rows.replace_all(&output[start..], "\n");
    let text = escapes.replace_all(&text, "");
    let line = text.rsplit('\n').next().unwrap_or_default();
    // A carriage return redraws the line: what follows the last one is what shows.
    let line = line.rsplit('\r').next().unwrap_or_default();
    if line.trim().is_empty() {
        return None;
    }
    COMPILED
        .iter()
        .any(|prompt| prompt.is_match(line))
        .then(|| {
            let shown = line.trim();
            match shown.char_indices().nth(SHOWN_CHARS) {
                Some((cut, _)) => format!("{}…", &shown[..cut]),
                None => shown.to_owned(),
            }
        })
}

/// Where an interactive operation stands with respect to its prompt.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum AtPrompt {
    /// Not waiting: not interactive, not running, or its output ends at no prompt.
    No,
    /// Its output ends at a prompt, but it was quiet for less than [`PROMPT_QUIET`]: it
    /// counts at this instant if nothing more comes.
    Soon(Instant),
    /// Waiting at this prompt.
    Yes(String),
}

impl Operation {
    /// The end of the output, at least [`TAIL_CHARS`] of it when there is that much.
    fn tail(&self) -> String {
        let mut tail: Vec<&str> = Vec::new();
        let mut chars = 0;
        for frame in self.record.frames.iter().rev() {
            tail.push(&frame.text);
            chars += frame.text.len();
            if chars >= TAIL_CHARS {
                break;
            }
        }
        tail.into_iter().rev().collect()
    }

    /// Whether this operation waits at a prompt at `now`.
    pub(super) fn at_prompt(&self, now: Instant) -> AtPrompt {
        let view = &self.record.view;
        let open = view
            .interactive
            .as_ref()
            .is_some_and(|interactive| interactive.input_open);
        let (true, true, Some(heard)) = (
            open && self.active && self.input.is_some(),
            matches!(view.state, OperationState::Running),
            self.heard,
        ) else {
            return AtPrompt::No;
        };
        match waiting_at(&self.tail()) {
            None => AtPrompt::No,
            Some(_) if now < heard + PROMPT_QUIET => AtPrompt::Soon(heard + PROMPT_QUIET),
            Some(prompt) => AtPrompt::Yes(prompt),
        }
    }

    /// The view an answer shows: the kept record, with whether it waits at a prompt now and,
    /// while it runs, the links its output asks a person to open (`links.rs`). The journal
    /// never keeps these; they are read from the output each time.
    pub(super) fn shown(&self) -> OperationView {
        let mut view = self.record.view.clone();
        let running = matches!(view.state, OperationState::Running);
        if let Some(interactive) = &mut view.interactive {
            interactive.awaiting_input = match self.at_prompt(Instant::now()) {
                AtPrompt::Yes(prompt) => Some(prompt),
                AtPrompt::No | AtPrompt::Soon(_) => None,
            };
            if running {
                interactive.links = super::links::offered(&plain(&self.tail()));
            }
        }
        view
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each prompt with the last lines it must match and some it must not.
    const CASES: [(&str, &[&str], &[&str]); 8] = [
        (
            "repl",
            &[">>> ", "... ", "> ", ">> ", "+ ", ">>> ... "],
            &["collecting ... ", "> quoted text", "a > b "],
        ),
        ("python", &["done>>> "], &["x >> y", ">>>"]),
        (
            "shell",
            &["user@host:~$ ", "bash-5.2# ", "$ ", "# ", "me@mac ~ % "],
            &["costs $ 5", "50% ", "progress 50% ", "echo $"],
        ),
        (
            "powershell",
            &[
                r"PS C:\Users\me> ",
                "PS /home/me> ",
                r"PS HKLM:\> ",
                r"[DBG]: PS C:\>> ",
            ],
            &["PS is short for postscript> ", r"PS C:\Users\me>"],
        ),
        (
            "cmd",
            &[r"C:\Users\me>", r"D:\>"],
            &[r"C:\Users\me> dir", "Copy C:\\a to C:\\b>"],
        ),
        (
            "yes_no",
            &[
                "Continue? [y/N] ",
                "Proceed ([y]/n)? [Y/n]",
                "Are you sure (yes/no)? ",
                "Overwrite (y/n)?",
                "Apply? [y/n/q] ",
            ],
            &["[y/N] was the answer.", "y/n"],
        ),
        (
            "secret",
            &[
                "Password: ",
                "[sudo] password for me: ",
                "Enter passphrase for key '/home/me/.ssh/id': ",
                "PIN: ",
            ],
            &["password: hunter2 accepted", "Password changed.", "spin: "],
        ),
        (
            "named",
            &[
                "mysql> ",
                "sqlite> ",
                "julia> ",
                "postgres=# ",
                "irb(main):001:0> ",
            ],
            &["error> found", "mysql>"],
        ),
    ];

    #[test]
    fn every_prompt_matches_its_lines_and_no_other() {
        assert_eq!(CASES.len(), PROMPTS.len(), "a case for every prompt");
        for ((name, waits, not), (prompt, compiled)) in
            CASES.iter().zip(PROMPTS.iter().zip(COMPILED.iter()))
        {
            assert_eq!(*name, prompt.name, "cases follow PROMPTS' order");
            for line in *waits {
                assert!(compiled.is_match(line), "{name} should match {line:?}");
                assert!(waiting_at(&format!("output\n{line}")).is_some(), "{line:?}");
            }
            for line in *not {
                assert!(
                    waiting_at(&format!("output\n{line}")).is_none(),
                    "{name}: {line:?}"
                );
            }
        }
    }

    #[test]
    fn only_the_last_line_counts_and_escapes_are_not_text() {
        assert_eq!(
            waiting_at(">>> \nprinted\n"),
            None,
            "output after the prompt"
        );
        assert_eq!(waiting_at("ok\r\n>>> ").as_deref(), Some(">>>"));
        assert_eq!(
            waiting_at("\x1b[?2004huser@host:~$ \x1b[0m").as_deref(),
            Some("user@host:~$")
        );
        assert_eq!(
            waiting_at("Microsoft Windows\x1b[3;1HC:\\Users\\me>").as_deref(),
            Some("C:\\Users\\me>")
        );
        assert_eq!(waiting_at("10%\r20%\r"), None, "a redrawn progress line");
        assert_eq!(waiting_at(""), None);
        let long = format!("{}\nPassword: ", "x".repeat(10 * TAIL_CHARS));
        assert_eq!(waiting_at(&long).as_deref(), Some("Password:"));
        let shown = waiting_at(&format!("{}$ ", "p".repeat(400))).unwrap();
        assert_eq!(
            shown.chars().count(),
            SHOWN_CHARS + 1,
            "cut, with an ellipsis"
        );
    }
}
