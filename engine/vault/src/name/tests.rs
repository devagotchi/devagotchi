use super::{Folder, Name, folder_word, name_word};

#[test]
fn a_name_is_written_like_an_environment_variable() {
    for good in ["VM140_SSH_PASSWORD", "A", "GITHUB_TOKEN_2", "X9_"] {
        assert_eq!(Name::parse(good).unwrap().as_str(), good);
    }
    for bad in [
        "",
        "vm140_ssh_password",
        "Vm140",
        "1PASSWORD",
        "_LEADING",
        "WITH-DASH",
        "WITH SPACE",
        "DOT.TED",
        "ÄPFEL",
    ] {
        let error = Name::parse(bad).unwrap_err();
        assert_eq!(error.code, "vault_name_invalid", "{bad:?}");
        assert!(error.message.contains("VM140_SSH_PASSWORD"), "{error}");
    }
    assert!(Name::parse(&"A".repeat(64)).is_ok());
    assert!(Name::parse(&"A".repeat(65)).is_err());
}

#[test]
fn a_name_windows_keeps_for_a_device_is_refused() {
    for device in ["CON", "NUL", "COM1", "LPT9", "AUX", "PRN"] {
        assert!(Name::parse(device).is_err(), "{device}");
    }
    assert!(Name::parse("CONSOLE_TOKEN").is_ok());
}

#[test]
fn a_folder_says_what_it_is_for_in_lower_case_words() {
    assert_eq!(
        Folder::parse("servers/vm140").unwrap().as_str(),
        "servers/vm140"
    );
    assert_eq!(
        Folder::parse("/servers/203.0.113.5/").unwrap().as_str(),
        "servers/203.0.113.5"
    );
    for bad in [
        "",
        "/",
        "Servers/vm140",
        "servers//vm140",
        "servers/../etc",
        "servers/.hidden",
        "servers/vm140.",
        "a/b/c/d/e/f/g",
        "servers/vm 140",
        "servers\\vm140",
        "servers/con",
        "servers/nul.txt",
    ] {
        let error = Folder::parse(bad).unwrap_err();
        assert_eq!(error.code, "vault_folder_invalid", "{bad:?}");
    }
    assert!(Folder::parse("a/b/c/d/e/f").is_ok());
}

#[test]
fn a_servers_address_becomes_a_name_and_a_folder() {
    assert_eq!(name_word("vm140"), "VM140");
    assert_eq!(name_word("vm140.example.com"), "VM140_EXAMPLE_COM");
    assert_eq!(name_word("203.0.113.5"), "SERVER_203_0_113_5");
    assert_eq!(name_word("2001:db8::1"), "SERVER_2001_DB8_1");
    assert_eq!(name_word("--"), "SERVER_");
    assert_eq!(folder_word("VM140"), "vm140");
    assert_eq!(folder_word("203.0.113.5"), "203.0.113.5");
    assert_eq!(folder_word("2001:db8::1"), "2001-db8-1");
    assert_eq!(folder_word("::"), "server");
    // What they make passes the rules.
    for server in ["vm140", "203.0.113.5", "host.example.com", "2001:db8::1"] {
        let name = format!("{}_SSH_PASSWORD", name_word(server));
        assert!(Name::parse(&name).is_ok(), "{name}");
        let folder = format!("servers/{}", folder_word(server));
        assert!(Folder::parse(&folder).is_ok(), "{folder}");
    }
}
