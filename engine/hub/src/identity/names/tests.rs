use super::model::{NamesFile, fold, looks_like_email, random_name, valid_label};

fn list(reserved: &[&str], blocked: &[&str], allowed: &[&str]) -> NamesFile {
    let owned = |words: &[&str]| words.iter().map(|w| w.to_string()).collect();
    NamesFile {
        reserved: owned(reserved),
        blocked: owned(blocked),
        allowed: owned(allowed),
    }
}

#[test]
fn look_alikes_fold_to_the_letters_they_pass_for() {
    for (seen, reads) in [
        ("Quiet Falcon", "quietfaicon"),
        // Fullwidth and mathematical letters, accents, zero-width and separators.
        ("\u{ff42}\u{ff41}\u{ff44}", "bad"),
        ("\u{1d41b}\u{1d41a}\u{1d41d}", "bad"),
        ("b\u{e4}d", "bad"),
        ("b\u{200b}a.d_-", "bad"),
        // Cyrillic and Greek letters that pass for Latin ones.
        ("\u{0430}dm\u{0456}n", "admin"),
        ("\u{03b1}dm\u{03b9}n", "admin"),
        // Digits and signs written for letters; 1, l, | and ! all read as i.
        ("4dm1n", "admin"),
        ("@dm!n", "admin"),
        ("he11o", "heiio"),
        ("hello", "heiio"),
        ("$h0p", "shop"),
    ] {
        assert_eq!(fold(seen), reads, "{seen}");
    }
    assert_eq!(fold(" -._ "), "");
}

#[test]
fn a_reserved_name_is_refused_saying_what_it_reads_as() {
    let names = list(&["admin", "devagotchi"], &[], &[]);
    let exact = names.check_username("admin").unwrap_err();
    assert_eq!(exact.code, "name_reserved");
    assert!(
        exact.message.contains("a name this hub keeps"),
        "{}",
        exact.message
    );
    let alike = names.check_username("adm1n").unwrap_err();
    assert_eq!(alike.code, "name_reserved");
    assert!(
        alike.message.contains("reads as \"admin\""),
        "{}",
        alike.message
    );
    assert_eq!(
        names.check_username("deva-gotchi").unwrap_err().code,
        "name_reserved"
    );
    // A name that merely holds a reserved one is not reserved.
    assert!(names.check_username("admin-team-7").is_ok());
    assert!(names.check_username("quiet-falcon-17").is_ok());
}

#[test]
fn a_blocked_word_is_refused_anywhere_and_never_repeated() {
    let names = list(&[], &["badword"], &[]);
    for name in ["badword", "my-badword-9", "b4dw0rd", "b\u{0430}dword"] {
        let refused = names.check_username(name).unwrap_err();
        assert_eq!(refused.code, "name_blocked", "{name}");
        assert!(!refused.message.contains("badword"), "{}", refused.message);
    }
    for name in ["B a d W o r d", "Mr. B\u{e4}dw\u{f6}rd", "\u{ff42}adword"] {
        assert_eq!(
            names.check_display(name).unwrap_err().code,
            "name_blocked",
            "{name}"
        );
    }
    assert!(names.check_display("Jesse").is_ok());
    assert!(names.clean("quiet-falcon-17"));
    assert!(!names.clean("badword-otter-12"));
}

#[test]
fn an_allowed_word_pardons_a_blocked_word_inside_it_only() {
    let names = list(&[], &["ass"], &["assessment", "class"]);
    assert!(names.check_display("Assessment team").is_ok());
    assert!(names.check_display("First class").is_ok());
    assert_eq!(names.check_display("ass").unwrap_err().code, "name_blocked");
    // Setting the allowed word aside leaves no blocked word across where it was.
    assert_eq!(
        names.check_display("classass").unwrap_err().code,
        "name_blocked"
    );
}

#[test]
fn an_email_is_never_a_name() {
    let names = NamesFile::default();
    for email in [
        "someone@example.com",
        " Someone.Else+tag@mail.example.org ",
        "someone\u{ff20}example.com",
    ] {
        assert!(looks_like_email(email), "{email}");
        assert_eq!(
            names.check_display(email).unwrap_err().code,
            "name_is_email",
            "{email}"
        );
        assert!(!names.shows(email));
    }
    for name in [
        "Jesse",
        "Jesse @ home",
        "@jesse",
        "jesse@home",
        "jesse@.com",
    ] {
        assert!(!looks_like_email(name), "{name}");
        assert!(names.shows(name), "{name}");
    }
}

#[test]
fn a_list_that_cannot_work_is_refused() {
    assert!(list(&["admin"], &["badword"], &["class"]).check().is_ok());
    assert!(
        list(&["-."], &[], &[])
            .check()
            .unwrap_err()
            .contains("reserved")
    );
    assert!(
        list(&[], &["ab"], &[])
            .check()
            .unwrap_err()
            .contains("shorter")
    );
    assert!(
        list(&[], &[], &[" "])
            .check()
            .unwrap_err()
            .contains("allowed")
    );
}

#[test]
fn the_built_in_site_reserves_its_own_addresses_and_names() {
    let site = crate::site::builtin();
    for kept in [
        "www",
        "api",
        "admin",
        "sign-in",
        "devagotchi",
        "shippin",
        "nomen",
    ] {
        assert_eq!(
            site.names.check_username(kept).unwrap_err().code,
            "name_reserved",
            "{kept}"
        );
    }
    assert!(site.names.check_username("quiet-falcon-17").is_ok());
}

#[test]
fn a_random_name_is_an_adjective_an_animal_and_a_number_and_a_valid_label() {
    let name = random_name([0, 0, 0]);
    assert_eq!(name, "amber-badger-10");
    for bytes in [[255, 255, 255], [17, 99, 3], [63, 64, 89]] {
        let name = random_name(bytes);
        assert!(valid_label(&name), "{name}");
        let parts: Vec<&str> = name.rsplitn(2, '-').collect();
        let number: u16 = parts[0].parse().unwrap();
        assert!((10..=99).contains(&number), "{name}");
    }
}

#[test]
fn every_word_is_distinct_and_a_label_by_itself() {
    let words: Vec<String> = (0..=255u8)
        .flat_map(|a| [random_name([a, 0, 0]), random_name([0, a, 0])])
        .collect();
    for word in &words {
        assert!(valid_label(word), "{word}");
    }
    let adjectives: std::collections::BTreeSet<String> = (0..64u8)
        .map(|a| {
            random_name([a, 0, 0])
                .split('-')
                .next()
                .unwrap()
                .to_string()
        })
        .collect();
    let animals: std::collections::BTreeSet<String> = (0..64u8)
        .map(|a| {
            random_name([0, a, 0])
                .split('-')
                .nth(1)
                .unwrap()
                .to_string()
        })
        .collect();
    assert_eq!((adjectives.len(), animals.len()), (64, 64));
}

#[test]
fn a_label_is_a_dns_label() {
    for good in ["abc", "quiet-falcon-17", "a1b", &"a".repeat(63)] {
        assert!(valid_label(good), "{good}");
    }
    for bad in [
        "ab",
        "-abc",
        "abc-",
        "Abc",
        "a_b",
        "a.b",
        "ünï",
        &"a".repeat(64),
        "",
    ] {
        assert!(!valid_label(bad), "{bad}");
    }
}
