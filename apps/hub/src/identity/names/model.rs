//! The friendly random name, the rule an address label keeps, and the site's word list: which
//! names nobody may take, which words no name may hold, and how look-alikes are read.

use devagotchi_contracts::{BridgeError, BridgeResult};
use serde::Deserialize;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// What a site says about names (`content/names.json`). A site that gives the file gives all
/// of it: it replaces the built-in one.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NamesFile {
    /// Names nobody may take as a username: the hub's own addresses, the product's names, and
    /// names that would pass for its staff. Matched whole, after folding (`adm1n` is `admin`).
    #[serde(default)]
    pub reserved: Vec<String>,
    /// Words no username or display name may hold anywhere, after folding: separators,
    /// accents and look-alike letters do not hide one.
    #[serde(default)]
    pub blocked: Vec<String>,
    /// Words a blocked word may sit inside without the name being refused (`assessment`).
    #[serde(default)]
    pub allowed: Vec<String>,
}

/// The fewest letters a blocked word folds to: a shorter one would refuse most names.
const SHORTEST_BLOCKED: usize = 3;

impl NamesFile {
    /// Why the list cannot be used, if it cannot: an entry that folds to nothing, or a blocked
    /// word too short to block anything but by accident.
    pub fn check(&self) -> Result<(), String> {
        for (list, entries) in [
            ("reserved", &self.reserved),
            ("blocked", &self.blocked),
            ("allowed", &self.allowed),
        ] {
            for entry in entries {
                let folded = fold(entry);
                if folded.is_empty() {
                    return Err(format!("{list}: {entry:?} has no letter or digit"));
                }
                if list == "blocked" && folded.chars().count() < SHORTEST_BLOCKED {
                    return Err(format!(
                        "blocked: {entry:?} is shorter than {SHORTEST_BLOCKED} letters, so it would refuse most names"
                    ));
                }
            }
        }
        Ok(())
    }

    /// This list with `more` reserved beside the site's own: the names a hub keeps whatever its
    /// site says (`crate::commercial::tenancy::hosts::model::kept_labels`).
    pub fn reserving(&self, more: impl IntoIterator<Item = String>) -> Self {
        let mut names = self.clone();
        for name in more {
            if !names
                .reserved
                .iter()
                .any(|held| held.eq_ignore_ascii_case(&name))
            {
                names.reserved.push(name);
            }
        }
        names
    }

    /// Refused with why when `label` (a valid label) may not be a username: it reads as a
    /// reserved name, or holds a blocked word.
    pub fn check_username(&self, label: &str) -> BridgeResult<()> {
        let folded = fold(label);
        if let Some(reserved) = self.reserved.iter().find(|entry| fold(entry) == folded) {
            let why = if reserved.eq_ignore_ascii_case(label) {
                format!("{label:?} is a name this hub keeps; choose another")
            } else {
                format!("{label:?} reads as {reserved:?}, a name this hub keeps; choose another")
            };
            return Err(BridgeError::new("name_reserved", why));
        }
        self.check_words(&folded)
    }

    /// Refused with why when `name` may not be shown as someone's name: an email address (an
    /// email stays private), or a blocked word in it.
    pub fn check_display(&self, name: &str) -> BridgeResult<()> {
        if looks_like_email(name) {
            return Err(BridgeError::new(
                "name_is_email",
                "a name is not an email address: an email stays private, so choose a name to show",
            ));
        }
        self.check_words(&fold(name))
    }

    /// Whether `name` may be shown as it is: the quiet form of `check_display`, for a name a
    /// sign-in provider gave.
    pub fn shows(&self, name: &str) -> bool {
        self.check_display(name).is_ok()
    }

    /// Whether `label` holds no blocked word: the check a random name passes.
    pub fn clean(&self, label: &str) -> bool {
        self.check_words(&fold(label)).is_ok()
    }

    fn check_words(&self, folded: &str) -> BridgeResult<()> {
        // An allowed word is set aside first, and a blank stands in its place, so no blocked
        // word is found across where it was.
        let mut rest = folded.to_string();
        for allowed in &self.allowed {
            let allowed = fold(allowed);
            if !allowed.is_empty() {
                rest = rest.replace(&allowed, " ");
            }
        }
        let blocked = self.blocked.iter().any(|word| {
            let word = fold(word);
            !word.is_empty() && rest.contains(&word)
        });
        if blocked {
            return Err(BridgeError::new(
                "name_blocked",
                "that name holds a word this hub does not allow (look-alike letters, accents and separators count); choose another",
            ));
        }
        Ok(())
    }
}

/// A name as it reads: compatibility forms made plain (`ｆｕｌｌ`, `𝐛𝐨𝐥𝐝`), accents dropped,
/// lowercase, letters of other scripts and signs that pass for a Latin letter made that letter,
/// and everything but letters and digits removed (spaces, dots, hyphens, zero-width
/// characters). Two names that read the same fold the same. The look-alikes are the common
/// ones (`look_alike`), not Unicode's whole confusables table.
pub fn fold(text: &str) -> String {
    text.nfkd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .map(look_alike)
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// The Latin letter a lowercase character passes for, else itself. `1`, `l`, `|` and `!` all
/// read as `i`: the same on both sides of every comparison, so `he11o` and `hello` meet.
fn look_alike(c: char) -> char {
    match c {
        // Digits and signs written for letters.
        '0' => 'o',
        '1' | 'l' | '|' | '!' | 'ı' | 'ɩ' => 'i',
        '3' | '€' => 'e',
        '4' | '@' => 'a',
        '5' | '$' => 's',
        '7' => 't',
        '8' => 'b',
        '9' => 'g',
        // Cyrillic.
        'а' => 'a',
        'в' => 'b',
        'с' => 'c',
        'ԁ' => 'd',
        'е' => 'e',
        'һ' | 'н' => 'h',
        'і' | 'ӏ' => 'i',
        'ј' => 'j',
        'к' => 'k',
        'м' => 'm',
        'о' => 'o',
        'р' => 'p',
        'ԛ' => 'q',
        'ѕ' => 's',
        'т' => 't',
        'у' | 'ү' => 'y',
        'ԝ' => 'w',
        'х' => 'x',
        // Greek.
        'α' => 'a',
        'β' => 'b',
        'ε' => 'e',
        'ι' => 'i',
        'κ' => 'k',
        'ν' => 'v',
        'ο' => 'o',
        'ρ' => 'p',
        'τ' => 't',
        'υ' => 'u',
        'χ' => 'x',
        'ζ' => 'z',
        // Latin letters that pass for others.
        'ɡ' => 'g',
        'ß' => 's',
        other => other,
    }
}

/// Whether `text` reads as an email address (`someone@example.com`): text, one `@`, and a
/// domain with a dot in it, with no space anywhere. A wide `＠` counts.
pub fn looks_like_email(text: &str) -> bool {
    let text: String = text.trim().nfkc().collect();
    let Some((local, domain)) = text.rsplit_once('@') else {
        return false;
    };
    !local.is_empty()
        && !text.chars().any(char::is_whitespace)
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
}

/// Gentle words only: a random name is shown to the person as their hub's address.
const ADJECTIVES: [&str; 64] = [
    "amber", "brave", "bright", "calm", "clever", "cosmic", "crisp", "curious", "daring", "eager",
    "early", "fancy", "fluffy", "gentle", "glad", "golden", "happy", "hardy", "honest", "humble",
    "jolly", "keen", "kind", "lively", "lucky", "mellow", "merry", "mighty", "misty", "nimble",
    "noble", "plucky", "polite", "proud", "quick", "quiet", "rapid", "ready", "rosy", "rustic",
    "shiny", "silent", "silver", "simple", "sleek", "snowy", "solar", "spry", "steady", "stellar",
    "sturdy", "sunny", "swift", "tidy", "tranquil", "trusty", "vivid", "warm", "wild", "windy",
    "wise", "witty", "zesty", "zippy",
];

const ANIMALS: [&str; 64] = [
    "badger", "beaver", "bison", "bobcat", "crane", "dingo", "dolphin", "eagle", "falcon",
    "ferret", "finch", "fox", "gazelle", "gecko", "heron", "ibis", "jackal", "jaguar", "kestrel",
    "koala", "lark", "lemur", "leopard", "lynx", "magpie", "marmot", "marten", "mink", "moose",
    "narwhal", "ocelot", "orca", "osprey", "otter", "owl", "panda", "panther", "parrot", "pelican",
    "penguin", "puffin", "quokka", "rabbit", "raven", "robin", "salmon", "seal", "sparrow",
    "stork", "swan", "tapir", "tiger", "toucan", "turtle", "walrus", "weasel", "whale", "wolf",
    "wombat", "wren", "yak", "zebra", "bee", "hawk",
];

/// A friendly random name, `<adjective>-<animal>-<10..99>`, from three random bytes: 64 × 64 ×
/// 90 = 368,640 of them, so a taken one is picked again (`crate::commercial::tenancy::hosts`).
pub fn random_name(random: [u8; 3]) -> String {
    format!(
        "{}-{}-{}",
        ADJECTIVES[usize::from(random[0]) % ADJECTIVES.len()],
        ANIMALS[usize::from(random[1]) % ANIMALS.len()],
        10 + u16::from(random[2]) % 90
    )
}

/// Whether `label` may be the first part of an address: a DNS label of lowercase letters,
/// digits and hyphens, 3 to 63 long, starting and ending with a letter or digit.
pub fn valid_label(label: &str) -> bool {
    let bytes = label.as_bytes();
    (3..=63).contains(&bytes.len())
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
        && bytes.first().is_some_and(u8::is_ascii_alphanumeric)
        && bytes.last().is_some_and(u8::is_ascii_alphanumeric)
}
