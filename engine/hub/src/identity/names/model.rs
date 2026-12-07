//! The friendly random name, and the rule an address label keeps.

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
/// 90 = 368,640 of them, so a taken one is picked again (`crate::tenancy::hosts`).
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
