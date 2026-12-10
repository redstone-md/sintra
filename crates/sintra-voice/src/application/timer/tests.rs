//! Timer phrases in Russian and English.

use super::TimerGrammar;
use crate::domain::timer::TimerIntent;

fn parse(text: &str) -> Option<TimerIntent> {
    TimerGrammar.parse(text)
}

fn set(seconds: u64, name: Option<&str>) -> Option<TimerIntent> {
    Some(TimerIntent::Set {
        seconds,
        name: name.map(str::to_owned),
    })
}

#[test]
fn russian_timers_are_set_with_their_duration_and_name() {
    assert_eq!(parse("Поставь таймер на 5 минут"), set(300, None));
    assert_eq!(parse("таймер на полчаса"), set(1800, None));
    assert_eq!(parse("поставь таймер на пять минут"), set(300, None));
    assert_eq!(parse("таймер на минуту"), set(60, None));
    assert_eq!(parse("таймер на полтора часа"), set(5400, None));
    assert_eq!(parse("таймер на 1 час 20 минут"), set(4800, None));
    assert_eq!(parse("засеки сорок пять секунд"), set(45, None));
    assert_eq!(
        parse("поставь таймер паста на 10 минут"),
        set(600, Some("паста"))
    );
}

#[test]
fn english_timers_are_set_with_their_duration_and_name() {
    assert_eq!(parse("Set a timer for 10 minutes"), set(600, None));
    assert_eq!(parse("set a timer for half an hour"), set(1800, None));
    assert_eq!(parse("start a 5-minute timer"), set(300, None));
    assert_eq!(parse("timer for an hour and a half"), set(5400, None));
    assert_eq!(
        parse("set a pasta timer for twenty minutes"),
        set(1200, Some("pasta"))
    );
    assert_eq!(
        parse("set a timer for 3 minutes called eggs"),
        set(180, Some("eggs"))
    );
}

#[test]
fn remaining_and_cancel_requests_are_recognized() {
    assert_eq!(
        parse("сколько осталось на таймере"),
        Some(TimerIntent::Remaining)
    );
    assert_eq!(
        parse("how much time is left on the timer"),
        Some(TimerIntent::Remaining)
    );
    assert_eq!(
        parse("отмени таймер"),
        Some(TimerIntent::Cancel { name: None })
    );
    assert_eq!(
        parse("cancel the pasta timer"),
        Some(TimerIntent::Cancel {
            name: Some("pasta".into())
        })
    );
}

#[test]
fn other_phrases_are_left_to_the_agent() {
    assert_eq!(parse("поставь таймер"), None);
    assert_eq!(parse("включи джаз"), None);
    assert_eq!(parse("what is a timer"), None);
    assert_eq!(parse("сколько минут до нового года"), None);
}
