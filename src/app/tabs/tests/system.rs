use std::time::Duration;

use crate::app::tabs::system::*;

#[test]
fn battery_time_is_hours_and_zero_padded_minutes() {
    assert_eq!(battery_time(Duration::from_secs(0)), "0h 00m");
    assert_eq!(battery_time(Duration::from_secs(5 * 60)), "0h 05m");
    assert_eq!(battery_time(Duration::from_secs(7_260)), "2h 01m");
    assert_eq!(
        battery_time(Duration::from_secs(10 * 3_600 + 59 * 60)),
        "10h 59m"
    );
}

#[test]
fn battery_time_drops_the_leftover_seconds() {
    assert_eq!(battery_time(Duration::from_secs(119)), "0h 01m");
}

#[test]
fn empty_facts_show_as_unknown() {
    assert_eq!(text_or_unknown(""), "???");
    assert_eq!(text_or_unknown("6.12.4"), "6.12.4");
}

#[test]
fn a_new_view_has_no_facts_yet() {
    assert!(SystemView::new().facts.hostname.is_empty());
}
