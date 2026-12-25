//! How strong a new password is (ADR 0020: the built-in account's password and every person's are
//! checked when they are chosen). NIST SP 800-63B-4, 3.1.1.2: a length floor, no composition rules,
//! and a check against values known to be common, expected or guessable. The claim, sign-up and
//! master-account pages draw the same score as the person types (`apps/web/src/routes/(access)/claim/state.ts`
//! mirrors it); this is the one that decides. No IO here.

/// What a password scores, 0 (refused) to 4 (strong), and why it is refused when it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Strength {
    pub score: u8,
    /// Why it may not be used, in plain words; `None` when it may.
    pub refused: Option<String>,
}

/// Passwords people choose most, and the hub's own words: never accepted, whatever their length.
const COMMON: &[&str] = &[
    "password",
    "password1",
    "password123",
    "passw0rd",
    "qwerty",
    "qwertyuiop",
    "qwerty123",
    "letmein",
    "welcome",
    "welcome1",
    "iloveyou",
    "admin",
    "admin123",
    "administrator",
    "changeme",
    "trustno1",
    "monkey",
    "dragon",
    "football",
    "baseball",
    "sunshine",
    "princess",
    "starwars",
    "whatever",
    "abc123",
    "123123",
    "111111",
    "000000",
    "1q2w3e4r",
    "1qaz2wsx",
    "zaq12wsx",
    "superman",
    "batman",
    "master",
    "secret",
    "default",
    "root",
    "toor",
];

/// Whether `text` is one character over and over, or a run up or down the alphabet or digits.
fn repeated_or_run(text: &str) -> bool {
    let bytes: Vec<u8> = text.bytes().collect();
    if bytes.len() < 3 {
        return false;
    }
    let same = bytes.iter().all(|b| *b == bytes[0]);
    let up = bytes.windows(2).all(|w| w[1] == w[0].wrapping_add(1));
    let down = bytes.windows(2).all(|w| w[1] == w[0].wrapping_sub(1));
    same || up || down
}

/// `password` as a person may choose it: at least `min` characters, not a common password, not
/// one character or a run, and not made of what the hub already knows about them (`known`: their
/// username, their email's name). Its score counts its length and kinds of character.
pub fn strength(password: &str, min: usize, known: &[&str]) -> Strength {
    let chars = password.chars().count();
    let refuse = |why: String| Strength {
        score: 0,
        refused: Some(why),
    };
    if chars < min {
        return refuse(format!("use at least {min} characters"));
    }
    let lower = password.to_lowercase();
    let folded: String = lower.chars().filter(|c| c.is_alphanumeric()).collect();
    let stripped = folded.trim_end_matches(|c: char| c.is_ascii_digit());
    if COMMON.contains(&lower.as_str())
        || COMMON.contains(&folded.as_str())
        || COMMON.contains(&stripped)
    {
        return refuse("that password is one of the most common; choose another".into());
    }
    if repeated_or_run(&lower) {
        return refuse("one character repeated, or a run like 12345678, is easy to guess".into());
    }
    for word in known {
        let word = word.trim().to_lowercase();
        let word = word.split('@').next().unwrap_or_default();
        if word.chars().count() >= 3 && lower.contains(word) {
            return refuse("leave your username and email out of your password".into());
        }
    }
    let kinds = [
        password.chars().any(|c| c.is_lowercase()),
        password.chars().any(|c| c.is_uppercase()),
        password.chars().any(|c| c.is_ascii_digit()),
        password.chars().any(|c| !c.is_alphanumeric()),
    ]
    .into_iter()
    .filter(|kind| *kind)
    .count();
    let score = match (chars, kinds) {
        (n, _) if n >= 20 => 4,
        (n, k) if n >= 15 && k >= 2 => 4,
        (n, _) if n >= 15 => 3,
        (n, k) if n >= 12 && k >= 3 => 3,
        (n, _) if n >= 12 => 2,
        (_, k) if k >= 3 => 2,
        _ => 1,
    };
    Strength {
        score,
        refused: None,
    }
}
