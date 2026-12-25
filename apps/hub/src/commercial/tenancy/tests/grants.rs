//! How a tenant holds its plan (increment 362, `tenancy/access/model.rs`): a grant the store
//! would not keep straight is refused, its audit line says how it is held, a comped plan ends
//! on its day, and an end date reads and writes as the UTC day it names.

use crate::commercial::tenancy::access::model::{
    Basis, Grant, cohort_ok, date_of, day_start, ended,
};

fn comped(cohort: &str, ends_at: Option<u64>) -> Grant {
    Grant {
        plan: "pro".into(),
        basis: Basis::Comped,
        cohort: cohort.into(),
        note: "my sister".into(),
        ends_at,
    }
}

#[test]
fn a_grant_says_how_it_is_held_and_refuses_what_it_cannot_keep() {
    let ends = day_start("2027-03-01");
    assert_eq!(
        comped("friends-and-family", ends).line(),
        "pro, comped for friends-and-family until 2027-03-01"
    );
    assert_eq!(
        Grant::standard("free").line(),
        "free",
        "a standard plan reads as it always did"
    );
    assert!(comped("friends-and-family", ends).check().is_ok());
    for bad in ["Friends", "-early", "late-", "a b", &"x".repeat(41)] {
        assert!(!cohort_ok(bad), "{bad:?}");
        assert_eq!(comped(bad, None).check().unwrap_err().code, "invalid_grant");
    }
    assert!(cohort_ok("") && cohort_ok("beta-2026"));
    let mut long = comped("", None);
    long.note = "n".repeat(201);
    assert_eq!(long.check().unwrap_err().code, "invalid_grant");
    let standard_ending = Grant {
        ends_at: ends,
        ..Grant::standard("pro")
    };
    assert!(
        standard_ending
            .check()
            .unwrap_err()
            .message
            .contains("only a comped plan ends")
    );
    for basis in Basis::ALL {
        assert_eq!(Basis::parse(basis.as_str()), Some(basis));
    }
    assert_eq!(Basis::parse("free"), None);
}

#[test]
fn a_comped_plan_ends_at_the_start_of_its_day() {
    let ends = day_start("2027-03-01").unwrap();
    assert!(!ended(Basis::Comped, Some(ends), ends - 1));
    assert!(ended(Basis::Comped, Some(ends), ends));
    assert!(!ended(Basis::Comped, None, u64::MAX), "no end, no ending");
    assert!(
        !ended(Basis::Standard, Some(ends), ends + 1),
        "only a comped plan ends"
    );
}

#[test]
fn an_end_date_is_the_utc_day_it_names() {
    assert_eq!(day_start("1970-01-01"), Some(0));
    assert_eq!(day_start("1970-01-02"), Some(86_400));
    assert_eq!(day_start("2000-03-01"), Some(951_868_800));
    assert_eq!(day_start("2024-02-29"), Some(1_709_164_800));
    for bad in [
        "2023-02-29",
        "2027-13-01",
        "2027-00-10",
        "2027-1-1",
        "next week",
        "",
        "1969-12-31",
    ] {
        assert_eq!(day_start(bad), None, "{bad:?}");
    }
    for date in ["2027-03-01", "2024-02-29", "1999-12-31"] {
        assert_eq!(date_of(day_start(date).unwrap()), date);
    }
}
