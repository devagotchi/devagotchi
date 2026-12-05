//! The settings' own rules, without a broker: a limit within its range, a value checked against
//! its key, and a change saved into broker.json with the rest of the file kept.

use super::*;

fn limits() -> Limits {
    Limits {
        output_limit_bytes: 262_144,
        max_operations: 64,
        max_concurrent: 4,
        default_shell: None,
    }
}

fn number(value: u64) -> Setting {
    Setting::Number(value)
}

#[test]
fn a_limit_changes_only_within_its_range_and_its_neighbours() {
    assert_eq!(
        limits()
            .with("max_concurrent", number(8))
            .unwrap()
            .max_concurrent,
        8
    );
    assert!(
        limits()
            .with("max_concurrent", number(65))
            .unwrap_err()
            .contains("1..=64")
    );
    assert!(
        limits()
            .with("max_operations", number(2))
            .unwrap_err()
            .contains("no greater than")
    );
    assert!(
        limits()
            .with("output_limit_bytes", number(10))
            .unwrap_err()
            .contains("1024..=")
    );
    let shell = limits()
        .with("default_shell", Setting::Shell(Some("cmd")))
        .unwrap();
    assert_eq!(
        (shell.default_shell, shell.max_concurrent),
        (Some("cmd"), 4)
    );
    assert_eq!(shell.saved("default_shell"), Some("cmd".into()));
    assert_eq!(
        limits().saved("default_shell"),
        None,
        "the OS's default is left out"
    );
    assert!(
        limits()
            .shown("default_shell")
            .contains("this OS's default")
    );
    assert_eq!(limits().shown("max_concurrent"), "4");
}

/// A limit takes a whole number and `default_shell` a name: the other way round is refused as
/// invalid_request, before anything is locked or saved.
#[test]
fn a_value_is_checked_against_its_key() {
    let text = |text: &str| SettingValue::Text(text.into());
    assert_eq!(
        Setting::of("max_concurrent", &SettingValue::Number(3)).unwrap(),
        number(3)
    );
    let words = Setting::of("max_concurrent", &text("3")).unwrap_err();
    assert_eq!(words.code, "invalid_request");
    assert!(words.message.contains("whole number"), "{words:?}");
    let shell = Setting::of("default_shell", &SettingValue::Number(1)).unwrap_err();
    assert_eq!(shell.code, "invalid_request");
    assert!(shell.message.contains("shell's name"), "{shell:?}");
    assert_eq!(
        Setting::of("default_shell", &text(" ")).unwrap(),
        Setting::Shell(None)
    );
    let unknown = Setting::of("default_shell", &text("tcsh")).unwrap_err();
    assert_eq!(unknown.code, "invalid_request");
    // Every machine has the first shell its OS lists as installed here.
    let installed = shells::here()[0];
    assert_eq!(
        Setting::of("default_shell", &text(&installed.to_uppercase())).unwrap(),
        Setting::Shell(Some(installed))
    );
}

#[test]
fn a_saved_setting_keeps_the_rest_of_the_file() {
    let dir = std::env::temp_dir().join(format!("dvg-settings-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("broker.json");
    std::fs::write(
        &file,
        r#"{"workspace": "/w", "exec_policy": "account", "max_concurrent": 4}"#,
    )
    .unwrap();
    let read =
        || -> serde_json::Value { serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap() };
    save(&file, "max_concurrent", Some(9.into())).unwrap();
    let back = read();
    assert_eq!(back["max_concurrent"], 9);
    assert_eq!(back["workspace"], "/w");
    assert_eq!(back["exec_policy"], "account");
    assert!(!dir.join("broker.json.saving").exists());
    save(&file, "default_shell", Some("pwsh".into())).unwrap();
    assert_eq!(read()["default_shell"], "pwsh");
    // Back to the OS's default: the key is gone, the rest stays.
    save(&file, "default_shell", None).unwrap();
    let back = read();
    assert!(back.get("default_shell").is_none(), "{back}");
    assert_eq!(back["max_concurrent"], 9);
    std::fs::remove_dir_all(dir).unwrap();
}

/// broker.json's `default_shell` is one of this OS's shells, or absent or empty for the OS's
/// own; anything else stops the broker from opening, as any bad setting does.
#[test]
fn broker_json_names_a_shell_of_this_os_or_none() {
    let config = |shell: Option<&str>| {
        let mut config: super::super::BrokerConfig =
            serde_json::from_str(r#"{"workspace": "/w"}"#).unwrap();
        config.default_shell = shell.map(str::to_owned);
        Limits::from_config(&config)
    };
    assert_eq!(config(None).unwrap().default_shell, None);
    assert_eq!(config(Some("")).unwrap().default_shell, None);
    let named = shells::names()[1];
    assert_eq!(config(Some(named)).unwrap().default_shell, Some(named));
    let refused = config(Some("tcsh")).unwrap_err();
    assert_eq!(refused.code, "invalid_config");
    assert!(refused.message.contains("default_shell"), "{refused:?}");
}
