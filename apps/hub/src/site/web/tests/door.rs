//! The landing page's words for a hosted hub follow how a stranger gets in now (POA&M 65,
//! `landing::Door`): the sign-ins offered, who may sign up and whether the first connect makes the
//! account; never a way in the hub does not have.

use super::landing::{first_button, hosted};

/// POA&M 65: a hosted hub's page says only what the hub does now, from the engine's answers: the
/// sign-ins its sign-in page offers (none but the email when no provider is set), who may sign up
/// (anyone, a waiting list, an invite, nobody), and whether the AI's first connect makes the
/// account. No rule but the first-connect one promises an account on connect, and nobody's offers
/// no sign-up at all.
#[test]
fn a_hosted_hubs_words_follow_how_a_stranger_gets_in() {
    use crate::{commercial::tenancy::access::Admission, site::web::landing::Door};
    let promises = [
        "made the moment it connects",
        "made when it first connects",
        "made on the spot",
        "that is your account made",
    ];
    // Anyone, by signing up, with no provider: the email alone, and no account on connect.
    let open = hosted(&Door::from(Admission::Open));
    assert!(open.contains("Sign up for free with your email,"), "{open}");
    assert!(first_button(&open).ends_with("href=\"/auth/login?tab=up\">Start for free"));
    // No provider it does not offer (the page names GitHub elsewhere, for the source).
    for word in promises
        .iter()
        .chain(&["with Google", "GitHub or your email"])
    {
        assert!(!open.contains(word), "{word}");
    }
    assert!(open.contains("sign in to your account here, and approve it once"));
    // A waiting list: it says so, on its button too, and names the providers set.
    let waiting = hosted(&Door {
        providers: vec!["GitHub".into()],
        ..Door::from(Admission::WaitingList)
    });
    assert!(waiting.contains("Join the waiting list with GitHub or your email"));
    assert!(first_button(&waiting).ends_with(">Join the waiting list"));
    // Only with an invite, even where the first connect would make an account.
    let invite = hosted(&Door {
        connects: true,
        ..Door::from(Admission::InviteOnly)
    });
    assert!(invite.contains("Sign-up is by invite for now"));
    assert!(first_button(&invite).ends_with(">Have an invite?"));
    assert!(!invite.contains("Sign up for free"));
    // Nobody: no sign-up anywhere on the page, only Sign in.
    let none = hosted(&Door::from(Admission::Nobody));
    assert!(none.contains("It takes no new sign-ups for now"));
    assert_eq!(
        first_button(&none),
        "class=\"button primary\" href=\"/auth/login\">Sign in"
    );
    for absent in [
        "tab=up",
        "Start for free",
        "Join the waiting list",
        "Have an invite?",
    ] {
        assert!(!none.contains(absent), "{absent}");
    }
    for html in [&waiting, &invite, &none] {
        for word in promises {
            assert!(!html.contains(word), "{word}");
        }
    }
}
