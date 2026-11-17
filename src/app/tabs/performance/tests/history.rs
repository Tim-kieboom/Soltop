use hardware_scanner::model::Percent;

use crate::app::tabs::performance::history::*;

fn filled(limit: usize, values: impl IntoIterator<Item = u32>) -> History<Percent> {
    let mut history = History::new(limit, 100.0);
    for value in values {
        history.push(Percent::new(value as f32));
    }
    history
}

#[test]
fn a_new_history_is_empty() {
    let history: History<Percent> = History::new(5, 100.0);
    assert!(history.recent(10).is_empty());
    assert_eq!(history.max(), 100.0);
}

#[test]
fn push_keeps_only_the_newest_limit_samples() {
    let history = filled(3, 1..=5);
    assert_eq!(history.recent(10), vec![3.0, 4.0, 5.0]);
}

#[test]
fn recent_returns_the_newest_samples_oldest_first() {
    let history = filled(10, 1..=5);
    assert_eq!(history.recent(2), vec![4.0, 5.0]);
}

#[test]
fn recent_asking_for_more_than_exists_returns_everything() {
    let history = filled(10, 1..=2);
    assert_eq!(history.recent(60), vec![1.0, 2.0]);
}

#[test]
fn recent_zero_is_empty() {
    let history = filled(10, 1..=3);
    assert!(history.recent(0).is_empty());
}

#[test]
fn set_max_changes_the_scale() {
    let mut history: History<Percent> = History::new(5, 100.0);
    history.set_max(250.5);
    assert_eq!(history.max(), 250.5);
}

#[test]
fn a_limit_of_one_keeps_just_the_latest_sample() {
    let history = filled(1, [7, 8, 9]);
    assert_eq!(history.recent(5), vec![9.0]);
}
