//! The AI command lines the hub installs, and each vendor's own installer (sources in
//! `.ai/ui/research/2026-12-12-launch-ui.md`): Claude Code from claude.ai's installer on its stable
//! channel, Codex from OpenAI's installer.

use schemars::JsonSchema;
use serde::Deserialize;

/// An AI's command line: Anthropic's Claude Code or OpenAI's Codex.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Cli {
    Claude,
    Codex,
}

/// The machine's system: Linux, macOS and WSL take the shell installer; Windows the PowerShell one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum System {
    Unix,
    Windows,
}

/// How a command line is installed: its name, its vendor, the vendor's own command, where that
/// command is documented, and how the person signs in once it is there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installer {
    pub name: &'static str,
    pub vendor: &'static str,
    pub command: &'static str,
    pub source: &'static str,
    pub sign_in: &'static str,
}

/// The vendor's installer of `cli` for `system`.
pub fn installer(cli: Cli, system: System) -> Installer {
    match (cli, system) {
        (Cli::Claude, System::Unix) => Installer {
            name: "Claude Code",
            vendor: "Anthropic",
            command: "curl -fsSL https://claude.ai/install.sh | bash -s stable",
            source: "https://code.claude.com/docs/en/setup",
            sign_in: CLAUDE_SIGN_IN,
        },
        (Cli::Claude, System::Windows) => Installer {
            name: "Claude Code",
            vendor: "Anthropic",
            command: "powershell -NoProfile -ExecutionPolicy Bypass -Command \"& ([scriptblock]::Create((irm https://claude.ai/install.ps1))) stable\"",
            source: "https://code.claude.com/docs/en/setup",
            sign_in: CLAUDE_SIGN_IN,
        },
        (Cli::Codex, System::Unix) => Installer {
            name: "Codex",
            vendor: "OpenAI",
            command: "curl -fsSL https://chatgpt.com/codex/install.sh | sh",
            source: "https://github.com/openai/codex",
            sign_in: CODEX_SIGN_IN,
        },
        (Cli::Codex, System::Windows) => Installer {
            name: "Codex",
            vendor: "OpenAI",
            command: "powershell -NoProfile -ExecutionPolicy Bypass -Command \"irm https://chatgpt.com/codex/install.ps1 | iex\"",
            source: "https://github.com/openai/codex",
            sign_in: CODEX_SIGN_IN,
        },
    }
}

const CLAUDE_SIGN_IN: &str = "Run `claude` once on the machine: it opens the person's browser to sign in (a Claude Pro, Max, Team or Enterprise plan, or a Console account); if no browser opens, press c to copy the link.";
const CODEX_SIGN_IN: &str = "Run `codex` once on the machine and choose Sign in with ChatGPT: it opens the person's browser. On a machine without a browser, `codex login --device-auth` shows a link and a code to enter.";

/// `ai_cli_install`'s input.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AiCliInstall {
    /// The machine's name.
    pub machine: String,
    pub cli: Cli,
    /// unix (Linux, macOS) or windows.
    pub system: System,
    /// The first call's request, to read the answer.
    pub request: Option<String>,
}
