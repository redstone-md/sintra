//! Next-run computation across zones and DST changes.

use super::Schedule;
use crate::domain::zone::Zone;
use jiff::Timestamp;
use jiff::civil::{Time, Weekday};

fn at(text: &str) -> Timestamp {
    text.parse().unwrap()
}

#[test]
fn a_daily_time_stays_local_across_a_dst_change() {
    let berlin = Zone::parse("Europe/Berlin").unwrap();
    let daily = Schedule::at_time(Time::constant(8, 0, 0, 0), &[]);
    // Summer time (UTC+2) ends on 2026-10-25; 08:00 local moves from 06:00Z to 07:00Z.
    let before = daily.next_after(at("2026-10-24T07:00:00Z"), &berlin);
    assert_eq!(before, Some(at("2026-10-25T07:00:00Z")));
    let saturday = daily.next_after(at("2026-10-23T07:00:00Z"), &berlin);
    assert_eq!(saturday, Some(at("2026-10-24T06:00:00Z")));
}

#[test]
fn a_time_skipped_by_dst_still_runs_that_day() {
    let new_york = Zone::parse("America/New_York").unwrap();
    // 02:30 does not exist on 2026-03-08; the run lands right after the gap.
    let cron = Schedule::cron("30 2 * * *").unwrap();
    let next = cron
        .next_after(at("2026-03-08T05:00:00Z"), &new_york)
        .unwrap();
    assert_eq!(next.to_zoned_datetime(new_york.tz()).date().day(), 8);
    assert!(next < at("2026-03-09T00:00:00Z"));
}

#[test]
fn weekdays_and_intervals_pick_the_next_matching_run() {
    let moscow = Zone::parse("Europe/Moscow").unwrap();
    // 2026-12-10 is a Thursday; the next Monday or Wednesday 07:30 is Monday the 14th.
    let alarm = Schedule::at_time(
        Time::constant(7, 30, 0, 0),
        &[Weekday::Wednesday, Weekday::Monday],
    );
    assert_eq!(
        alarm,
        Schedule::Cron {
            pattern: "30 7 * * 1,3".into()
        }
    );
    assert_eq!(
        alarm.next_after(at("2026-12-10T12:00:00Z"), &moscow),
        Some(at("2026-12-14T04:30:00Z"))
    );
    let every = Schedule::every(3600, at("2026-12-10T10:00:00Z")).unwrap();
    assert_eq!(
        every.next_after(at("2026-12-10T12:00:00Z"), &moscow),
        Some(at("2026-12-10T13:00:00Z"))
    );
    assert!(Schedule::every(10, at("2026-12-10T10:00:00Z")).is_err());
    assert!(Schedule::cron("every day").is_err());
}
