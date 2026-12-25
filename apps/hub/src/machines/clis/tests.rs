use std::collections::BTreeMap;

use super::model::{Cli, System, installer};
use super::service::{APPROVED, INSTALL, ask, finish};

#[test]
fn each_install_is_its_vendors_own_command_from_its_own_source() {
    let claude = installer(Cli::Claude, System::Unix);
    assert_eq!(
        claude.command,
        "curl -fsSL https://claude.ai/install.sh | bash -s stable"
    );
    assert_eq!(claude.source, "https://code.claude.com/docs/en/setup");
    assert!(
        installer(Cli::Claude, System::Windows)
            .command
            .contains("https://claude.ai/install.ps1))) stable")
    );
    assert_eq!(
        installer(Cli::Codex, System::Unix).command,
        "curl -fsSL https://chatgpt.com/codex/install.sh | sh"
    );
    assert!(
        installer(Cli::Codex, System::Windows)
            .command
            .contains("irm https://chatgpt.com/codex/install.ps1 | iex")
    );
    for cli in [Cli::Claude, Cli::Codex] {
        for system in [System::Unix, System::Windows] {
            let each = installer(cli, system);
            assert!(
                each.source.starts_with("https://") && each.command.contains("https://"),
                "{each:?}"
            );
            assert!(!each.sign_in.is_empty());
        }
    }
}

#[test]
fn the_person_is_asked_with_the_command_and_only_install_approves() {
    let claude = installer(Cli::Claude, System::Unix);
    let asked = ask(&claude, "dabo");
    assert_eq!(asked.action, "ai_cli_install");
    assert!(
        asked.summary.contains("Claude Code on dabo"),
        "{}",
        asked.summary
    );
    assert!(
        asked.message.contains(claude.command) && asked.message.contains(claude.source),
        "{}",
        asked.message
    );
    assert_eq!(asked.given["command"], claude.command);
    assert_eq!(asked.needs[0].choices, vec![INSTALL.to_string()]);
    assert_eq!(asked.needs[0].link.as_deref(), Some(claude.source));
    let approved = finish(&BTreeMap::from([("go".to_string(), INSTALL.to_string())])).unwrap();
    assert_eq!(approved.recorded, APPROVED);
    assert_eq!(finish(&BTreeMap::new()).unwrap_err().code, "invalid_answer");
    assert_eq!(
        finish(&BTreeMap::from([("go".to_string(), "Later".to_string())]))
            .unwrap_err()
            .code,
        "invalid_answer"
    );
}
