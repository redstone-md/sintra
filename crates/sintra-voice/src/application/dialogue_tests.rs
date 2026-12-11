use super::{Phrase, Reaction};
use crate::domain::conversation::{
    BargeInScope, Conversation, ConversationNotice, ConversationPolicy, FollowUpScope,
};
use crate::{Addressing, FastPath, ListenModes, VoiceDecision, VoiceRouter};
use sintra_shared::Locale;
use std::time::{Duration, Instant};

const ALEX: u64 = 1;
const BORIS: u64 = 2;

fn router() -> VoiceRouter {
    VoiceRouter::new(
        Addressing::default(),
        FastPath::default(),
        ListenModes::default(),
    )
}

fn phrase(user: u64, text: &str, at: Instant) -> Phrase<'_> {
    Phrase {
        user,
        text,
        locale: Locale::Ru,
        started: at,
        armed: false,
        answering: None,
    }
}

fn secs(n: u64) -> Duration {
    Duration::from_secs(n)
}

fn is_agent(reaction: &Reaction) -> bool {
    matches!(reaction, Reaction::Route(VoiceDecision::Agent { .. }))
}

const IGNORED: Reaction = Reaction::Route(VoiceDecision::Ignore);

/// The window opens when the reply ends, renews with each exchange, and
/// only the person answered may skip the name.
#[test]
fn a_follow_up_window_opens_renews_and_expires() {
    let r = router();
    let mut c = Conversation::new(ConversationPolicy::default());
    let t = Instant::now();
    assert!(is_agent(&r.react(
        &phrase(ALEX, "синтра как дела", t),
        t,
        &mut c
    )));
    // Speech without the name while the reply is still being given is not
    // a follow-up unless it interrupted.
    assert_eq!(
        r.react(&phrase(ALEX, "а у тебя", t + secs(1)), t + secs(1), &mut c),
        IGNORED
    );
    c.replied(t + secs(3));
    assert!(is_agent(&r.react(
        &phrase(ALEX, "а погода какая", t + secs(9)),
        t + secs(10),
        &mut c
    )));
    assert_eq!(
        r.react(
            &phrase(BORIS, "а у меня", t + secs(10)),
            t + secs(11),
            &mut c
        ),
        IGNORED
    );
    c.replied(t + secs(12));
    // Filler inside the window is chatter between people.
    assert_eq!(
        r.react(&phrase(ALEX, "ну блин", t + secs(13)), t + secs(14), &mut c),
        IGNORED
    );
    assert!(is_agent(&r.react(
        &phrase(ALEX, "и завтра", t + secs(19)),
        t + secs(20),
        &mut c
    )));
    c.replied(t + secs(21));
    assert_eq!(
        r.react(
            &phrase(ALEX, "и послезавтра", t + secs(30)),
            t + secs(31),
            &mut c
        ),
        IGNORED
    );
}

#[test]
fn another_speaker_by_name_takes_the_window_and_goodbye_closes_it() {
    let r = router();
    let mut c = Conversation::new(ConversationPolicy::default());
    let t = Instant::now();
    r.react(&phrase(ALEX, "синтра привет", t), t, &mut c);
    c.replied(t + secs(1));
    assert!(is_agent(&r.react(
        &phrase(BORIS, "синтра а ты кто", t + secs(2)),
        t + secs(3),
        &mut c
    )));
    c.replied(t + secs(4));
    assert_eq!(
        r.react(
            &phrase(ALEX, "расскажи еще", t + secs(5)),
            t + secs(6),
            &mut c
        ),
        IGNORED
    );
    assert_eq!(
        r.react(
            &phrase(BORIS, "спасибо всё", t + secs(5)),
            t + secs(6),
            &mut c
        ),
        Reaction::Goodbye
    );
    assert_eq!(
        r.react(&phrase(BORIS, "и еще", t + secs(7)), t + secs(8), &mut c),
        IGNORED
    );

    let mut room = Conversation::new(ConversationPolicy {
        follow_up_scope: FollowUpScope::Room,
        ..ConversationPolicy::default()
    });
    r.react(&phrase(ALEX, "синтра привет", t), t, &mut room);
    room.replied(t + secs(1));
    assert!(is_agent(&r.react(
        &phrase(BORIS, "а меня как зовут", t + secs(2)),
        t + secs(3),
        &mut room
    )));
}

#[test]
fn chat_mode_turns_on_off_and_ends_when_idle() {
    let r = router();
    let mut c = Conversation::new(ConversationPolicy::default());
    let t = Instant::now();
    assert_eq!(
        r.react(&phrase(ALEX, "синтра давай поболтаем", t), t, &mut c),
        Reaction::Notice(ConversationNotice::ChatOn)
    );
    let later = t + secs(60);
    assert!(is_agent(&r.react(
        &phrase(BORIS, "как тебе погода", later),
        later,
        &mut c
    )));
    assert_eq!(
        r.react(&phrase(BORIS, "хватит болтать", later), later, &mut c),
        Reaction::Notice(ConversationNotice::ChatOff)
    );
    assert_eq!(
        r.react(&phrase(BORIS, "как тебе дождь", later), later, &mut c),
        IGNORED
    );

    r.react(&phrase(ALEX, "sintra let's chat", t), t, &mut c);
    assert_eq!(c.expire(t + secs(60)), None);
    assert_eq!(c.expire(t + secs(181)), Some(Locale::Ru));
    let quiet = t + secs(200);
    assert_eq!(
        r.react(&phrase(BORIS, "как тебе дождь", quiet), quiet, &mut c),
        IGNORED
    );
}

/// "Стоп" over a reply stops it without a turn, and the window passes to
/// whoever interrupted; music "стоп" still works when nothing is spoken.
#[test]
fn hush_stops_the_reply_and_the_interrupter_goes_on_without_the_name() {
    let r = router();
    let mut c = Conversation::new(ConversationPolicy::default());
    let t = Instant::now();
    r.react(&phrase(ALEX, "синтра расскажи сказку", t), t, &mut c);
    let speaking = Phrase {
        answering: Some(ALEX),
        ..phrase(BORIS, "стоп", t + secs(2))
    };
    assert_eq!(r.react(&speaking, t + secs(3), &mut c), Reaction::Hush);
    assert!(is_agent(&r.react(
        &phrase(BORIS, "лучше анекдот", t + secs(4)),
        t + secs(5),
        &mut c
    )));
    assert!(matches!(
        r.react(
            &phrase(ALEX, "синтра стоп", t + secs(60)),
            t + secs(60),
            &mut c
        ),
        Reaction::Route(VoiceDecision::Fast(_))
    ));

    let answered_only = Conversation::new(ConversationPolicy {
        barge_in_scope: BargeInScope::Answered,
        ..ConversationPolicy::default()
    });
    assert!(answered_only.may_barge(ALEX, Some(ALEX)));
    assert!(!answered_only.may_barge(BORIS, Some(ALEX)));
}

/// Side talk in a group must not cut off the reply someone is listening to.
#[test]
fn only_the_name_or_stop_lets_others_stop_a_reply() {
    let r = router();
    assert!(!r.stops_reply("да я тоже так думаю"));
    assert!(r.stops_reply("синтра подожди"));
    assert!(r.stops_reply("стоп"));
}
