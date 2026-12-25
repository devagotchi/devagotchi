//! The display rules (`display::service`'s first half): a group under five never shown, and the
//! counts withheld beside it so a total cannot give it away.

use super::super::service::*;
use crate::ops::analytics::display::model::{Count, Withheld};

const FEWER: Option<Withheld> = Some(Withheld::Fewer);
const INFERABLE: Option<Withheld> = Some(Withheld::Inferable);

#[test]
fn a_group_under_five_is_not_shown() {
    for group in 1..5 {
        assert_eq!(alone(group), FEWER, "{group}");
        assert_eq!(count(group, alone(group)), Count::Withheld(Withheld::Fewer));
    }
    // Nobody is not a group of anyone, and five is the smallest shown.
    assert_eq!(count(0, alone(0)), Count::Shown(0));
    assert_eq!(count(5, alone(5)), Count::Shown(5));
    // A cell's group decides for what it carries: 40 views of 3 visitors are not shown.
    assert_eq!(count(40, alone(3)), Count::Withheld(Withheld::Fewer));
}

#[test]
fn with_no_total_beside_it_only_the_small_cells_go() {
    let held = list(&[12, 3, 0, 7], None);
    assert_eq!(held.cells, vec![None, FEWER, None, None]);
    assert_eq!(held.total, None);
}

#[test]
fn one_cell_withheld_beside_its_total_takes_the_next_smallest_with_it() {
    // Computer 120, phone 3, of 123 visitors: the phone's 3 would be 123 - 120.
    let held = list(&[120, 3], Some(123));
    assert_eq!(held.cells, vec![INFERABLE, FEWER]);
    assert_eq!(held.total, None);
    // The smallest shown goes, not the largest; zero is never needed.
    let held = list(&[60, 0, 9, 2, 30], Some(101));
    assert_eq!(held.cells, vec![None, None, INFERABLE, FEWER, None]);
}

#[test]
fn withheld_cells_that_add_up_to_under_five_take_another() {
    // 1 and 2 withheld still say 3 people are in them together.
    let held = list(&[50, 1, 2, 8], Some(61));
    assert_eq!(held.cells, vec![None, FEWER, FEWER, INFERABLE]);
    // 4 and 3 are 7 together: enough.
    let held = list(&[50, 4, 3, 8], Some(65));
    assert_eq!(held.cells, vec![None, FEWER, FEWER, None]);
}

#[test]
fn when_no_cell_is_left_to_withhold_the_total_goes() {
    // Pages overlap (one visitor sees several), so their groups need not add to the total's.
    let held = list(&[2, 0], Some(9));
    assert_eq!(held.cells, vec![FEWER, None]);
    assert_eq!(held.total, INFERABLE);
}

#[test]
fn a_small_total_is_fewer_and_nothing_is_worked_out_from_it() {
    let held = list(&[3, 1], Some(4));
    assert_eq!(held.cells, vec![FEWER, FEWER]);
    assert_eq!(held.total, FEWER);
    let held = list(&[], Some(0));
    assert_eq!(held.total, None);
}

#[test]
fn several_lists_against_one_total_keep_the_strictest() {
    assert_eq!(either(None, INFERABLE), INFERABLE);
    assert_eq!(either(INFERABLE, FEWER), FEWER);
    assert_eq!(either(None, None), None);
}
