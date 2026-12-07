use super::model::{random_name, valid_label};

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
