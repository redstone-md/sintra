//! Scheduler use cases over an in-memory store and a recording delivery.

mod catch_up;
mod delivery;

use crate::application::requester::Requester;
use crate::application::service::{Scheduler, SchedulerSettings};
use crate::domain::ports::DeliveryPort;
use crate::domain::target::Route;
use crate::domain::zone::Zone;
use crate::infrastructure::memory::MemoryJobs;
use async_trait::async_trait;
use sintra_identity::{Acl, Assurance};
use sintra_shared::{ChannelId, ConversationId, DomainError, Locale, Origin};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const ACL: &str = r#"
[[people]]
id = "alex"
roles = ["owner"]
timezone = "Europe/Moscow"
accounts = ["telegram:100", "discord:200"]

[[people]]
id = "sam"
roles = ["member"]
accounts = ["telegram:300"]

[[rules]]
roles = ["owner"]
allow = ["*"]

[[rules]]
roles = ["member"]
allow = ["reminder.*"]
"#;

/// Records deliveries; voice routes fail, as when the bot left the room.
#[derive(Default)]
struct Recorder {
    sent: Mutex<Vec<(Route, String)>>,
}

impl Recorder {
    fn sent(&self) -> Vec<(Route, String)> {
        self.sent.lock().unwrap().clone()
    }
}

#[async_trait]
impl DeliveryPort for Recorder {
    async fn deliver(&self, route: &Route, text: &str) -> Result<(), DomainError> {
        if route.is_spoken() {
            return Err(DomainError::unavailable("no longer in that voice channel"));
        }
        self.sent
            .lock()
            .unwrap()
            .push((route.clone(), text.to_owned()));
        Ok(())
    }
}

fn scheduler() -> (Arc<Scheduler>, Arc<Recorder>, Arc<MemoryJobs>) {
    let acl = Acl::from_toml(ACL).unwrap();
    let store = Arc::new(MemoryJobs::default());
    let recorder = Arc::new(Recorder::default());
    let settings = SchedulerSettings {
        grace: Duration::from_secs(300),
        zone: Zone::utc(),
        ..SchedulerSettings::default()
    };
    let scheduler = Scheduler::new(
        store.clone(),
        recorder.clone(),
        sintra_identity::ToolGate::new(acl.policy),
        acl.directory,
        settings,
    );
    (Arc::new(scheduler), recorder, store)
}

/// `person` writing on `channel` in `conversation`, or speaking in a Discord
/// voice room when `voice` is set.
fn requester(
    person: &str,
    channel: &str,
    conversation: &str,
    sender: &str,
    voice: bool,
) -> Requester {
    let acl = Acl::from_toml(ACL).unwrap();
    let principal = acl
        .directory
        .resolve(&ChannelId::new(channel), sender, Locale::Ru)
        .unwrap();
    assert_eq!(principal.id.as_str(), person);
    Requester {
        principal,
        assurance: Assurance::Account,
        audience: 1,
        origin: Some(Origin {
            channel: ChannelId::new(channel),
            conversation: ConversationId::new(conversation),
            sender: sender.into(),
            voice: voice.then(|| format!("voice:1:{conversation}:{sender}")),
        }),
    }
}
