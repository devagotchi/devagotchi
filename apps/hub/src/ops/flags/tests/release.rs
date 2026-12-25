//! Release flags are "time bombs" (Hodgson, Feature Toggles): each carries its last day, and this
//! test fails the day after, so the unfinished work it hides is finished and the flag deleted,
//! or its date is moved, with a reason, in the change that moves it.

use crate::ops::flags::model::{Due, Kind, registry};
use crate::ops::flags::service::{day_number, last_day};

/// `YYYY-MM-DD`, a real day.
fn a_day(date: &str) -> bool {
    let parts: Vec<&str> = date.split('-').collect();
    let number =
        |part: &str, len: usize| part.len() == len && part.bytes().all(|b| b.is_ascii_digit());
    parts.len() == 3
        && number(parts[0], 4)
        && number(parts[1], 2)
        && number(parts[2], 2)
        && (1..=12).contains(&parts[1].parse::<u32>().unwrap_or(0))
        && (1..=31).contains(&parts[2].parse::<u32>().unwrap_or(0))
}

#[test]
fn no_release_flag_is_past_its_last_day() {
    let now = i64::try_from(crate::engine::system::now_secs()).unwrap();
    let today = crate::ops::analytics::http::date_of(now);
    let mut released = 0;
    for flag in registry() {
        let Kind::Release { remove_by } = flag.kind else {
            continue;
        };
        released += 1;
        assert!(
            a_day(remove_by),
            "{}: its last day is a date, YYYY-MM-DD, not {remove_by:?}",
            flag.key
        );
        assert!(
            remove_by >= today.as_str(),
            "{} was to be gone by {remove_by} (today is {today}): finish the work it hides and \
delete the flag with every check of it, or move its date in the domain's model with the reason",
            flag.key
        );
    }
    assert!(released > 0);
}

#[test]
fn a_day_is_a_date_and_nothing_else_is() {
    assert!(a_day("2027-01-31"));
    assert!(!a_day("2027-1-31"));
    assert!(!a_day("2027-13-01"));
    assert!(!a_day("soon"));
}

#[test]
fn a_last_day_says_how_near_it_is() {
    // 2027-01-31 is day 20849 from 1970-01-01, as the analytics' date of it says.
    let day = day_number("2027-01-31").unwrap();
    assert_eq!(
        crate::ops::analytics::http::date_of(day * 86_400),
        "2027-01-31"
    );
    assert_eq!(day_number("1970-01-01"), Some(0));
    assert_eq!(day_number("2000-02-29"), Some(11_016));
    assert_eq!(day_number("soon"), None);
    assert_eq!(last_day("2027-01-31", day - 30).due, Due::Ahead);
    assert_eq!(last_day("2027-01-31", day - 14).due, Due::Soon);
    let on_the_day = last_day("2027-01-31", day);
    assert_eq!((on_the_day.days_left, on_the_day.due), (0, Due::Soon));
    let after = last_day("2027-01-31", day + 1);
    assert_eq!((after.days_left, after.due), (-1, Due::Past));
}
