//! A simulated Discord voice room for multi-speaker scenarios: people push
//! phrases as the room does, the real host and agent run the turns, and a
//! fake model records every request it gets.

use super::host::Fixed;
use crate::{ChannelHost, ChannelRegistry, CommandService};
use async_trait::async_trait;
use sintra_agent::{Agent, AgentOptions, HistoryStore, SessionStore};
use sintra_channels::{
    Caps, Channel, ConversationKind, InboundEvent, InboundSink, Modality, OutboundMessage,
    ReplyStream, RoomMember, VoiceMeta,
};
use sintra_identity::{Acl, ToolGate};
use sintra_llm::{Completion, CompletionRequest, Message, Provider, ProviderChain, ProviderError};
use sintra_shared::{ChannelId, ConversationId, DomainError, Locale};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio_util::sync::CancellationToken;

/// Alex is named in `acl.toml`; the other two share a Discord nickname.
pub(super) const ALEX: &str = "1001";
pub(super) const MAX_A: &str = "2002";
pub(super) const MAX_B: &str = "3003";
const PEOPLE: [(&str, &str); 3] = [(ALEX, "xX_alex_Xx"), (MAX_A, "Max"), (MAX_B, "Max")];
const ACL: &str = "\
[[people]]\nid = \"alex\"\nname = \"Лёша\"\nroles = [\"owner\"]\naccounts = [\"discord:1001\"]\n\
[[people]]\nid = \"max1\"\nroles = [\"member\"]\naccounts = [\"discord:2002\"]\n\
[[people]]\nid = \"max2\"\nroles = [\"member\"]\naccounts = [\"discord:3003\"]\n\
[[rules]]\nroles = [\"owner\", \"member\"]\nallow = [\"*\"]\n";
/// History key of the room's voice channel.
pub(super) const KEY: &str = "discord:room";

/// Records each request; while `gated`, every answer waits for a permit,
/// so a test decides how long a turn runs.
pub(super) struct RecordingModel {
    pub(super) requests: Mutex<Vec<Vec<Message>>>,
    pub(super) gate: Semaphore,
    pub(super) gated: bool,
}

#[async_trait]
impl Provider for RecordingModel {
    fn name(&self) -> &str {
        "recording"
    }

    async fn complete(&self, request: &CompletionRequest) -> Result<Completion, ProviderError> {
        let turn = {
            let mut requests = self.requests.lock().unwrap();
            requests.push(request.messages.clone());
            requests.len()
        };
        if self.gated {
            self.gate.acquire().await.unwrap().forget();
        }
        Ok(Completion {
            text: format!("reply {turn}"),
            ..Completion::default()
        })
    }
}

/// The reply stream of one turn, cut off the way the room does it.
pub(super) struct RoomStream {
    pub(super) user: String,
    cancel: CancellationToken,
    heard: Mutex<Option<String>>,
    pub(super) finished: Mutex<Option<String>>,
}

impl RoomStream {
    /// Someone talked over the reply after `heard` was spoken; when the
    /// asker cut it off before anything was said, the room carries their
    /// request instead and reports nothing heard.
    pub(super) fn interrupt(&self, by: &str, heard: &str) {
        let carried = by == self.user && heard.is_empty();
        *self.heard.lock().unwrap() = (!carried).then(|| heard.to_owned());
        self.cancel.cancel();
    }
}

impl ReplyStream for RoomStream {
    fn delta(&self, _text: &str) {}

    fn finish(&self, reply: &str) {
        *self.finished.lock().unwrap() = Some(reply.to_owned());
    }

    fn heard(&self) -> Option<String> {
        self.heard.lock().unwrap().clone()
    }
}

/// The voice channel: one reply stream per turn, named by its asker.
pub(super) struct Room {
    id: ChannelId,
    pub(super) streams: Mutex<Vec<Arc<RoomStream>>>,
    pub(super) sent: Mutex<Vec<String>>,
}

#[async_trait]
impl Channel for Room {
    fn id(&self) -> &ChannelId {
        &self.id
    }

    fn caps(&self) -> Caps {
        Caps::default()
    }

    async fn start(&self, _sink: Arc<dyn InboundSink>) -> Result<(), DomainError> {
        Ok(())
    }

    async fn send(&self, message: OutboundMessage) -> Result<(), DomainError> {
        self.sent.lock().unwrap().push(message.text);
        Ok(())
    }

    async fn reply_stream(
        &self,
        handle: &str,
        cancel: CancellationToken,
    ) -> Option<Arc<dyn ReplyStream>> {
        let stream = Arc::new(RoomStream {
            user: handle.trim_start_matches("voice:").to_owned(),
            cancel,
            heard: Mutex::default(),
            finished: Mutex::default(),
        });
        self.streams.lock().unwrap().push(stream.clone());
        Some(stream)
    }

    async fn stop(&self) -> Result<(), DomainError> {
        Ok(())
    }
}

/// The real host and agent over the recording model and the room.
pub(super) struct Sim {
    pub(super) host: ChannelHost,
    pub(super) model: Arc<RecordingModel>,
    pub(super) room: Arc<Room>,
    pub(super) history: Arc<SessionStore>,
}

impl Sim {
    pub(super) fn new(gated: bool) -> Self {
        let acl = Acl::from_toml(ACL).unwrap();
        let model = Arc::new(RecordingModel {
            requests: Mutex::default(),
            gate: Semaphore::new(0),
            gated,
        });
        let chain = ProviderChain::new(vec![model.clone() as Arc<dyn Provider>]);
        let tools = sintra_tools::ToolRegistry::new(ToolGate::new(acl.policy.clone()));
        let agent = Agent::new(Arc::new(tools), AgentOptions::default());
        let history = Arc::new(SessionStore::new(8, 200));
        let commands = CommandService::new(
            agent,
            Arc::new(Fixed(Arc::new(chain))),
            history.clone(),
            ToolGate::new(acl.policy.clone()),
        );
        let room = Arc::new(Room {
            id: ChannelId::new("discord"),
            streams: Mutex::default(),
            sent: Mutex::default(),
        });
        let channels = Arc::new(ChannelRegistry::new());
        channels.insert(room.clone());
        let host = ChannelHost::new(Arc::new(commands), acl.directory, channels);
        Self {
            host,
            model,
            room,
            history,
        }
    }

    /// `user` says `text` to Sintra, as the room pushes a final transcript.
    pub(super) async fn say(&self, user: &str, text: &str) {
        let name = PEOPLE.iter().find(|(id, _)| *id == user).unwrap().1;
        let present = PEOPLE
            .iter()
            .map(|(sender, name)| RoomMember {
                sender: (*sender).into(),
                name: (*name).into(),
            })
            .collect();
        let event = InboundEvent {
            channel: ChannelId::new("discord"),
            conversation: ConversationId::new("room"),
            kind: ConversationKind::Group { members: Some(3) },
            sender: user.into(),
            sender_name: name.into(),
            text: text.into(),
            modality: Modality::Voice,
            voice: Some(VoiceMeta {
                locale: Locale::En,
                addressed: true,
                room_size: 3,
                present,
                earlier: Vec::new(),
            }),
            reply_handle: Some(format!("voice:{user}")),
        };
        self.host.push(event).await;
    }

    /// Waits until the model got `count` requests.
    pub(super) async fn requests(&self, count: usize) -> Vec<Vec<Message>> {
        self.wait(|| self.model.requests.lock().unwrap().len() >= count)
            .await;
        self.model.requests.lock().unwrap().clone()
    }

    /// Waits until `count` turns opened their reply stream.
    pub(super) async fn stream(&self, index: usize) -> Arc<RoomStream> {
        self.wait(|| self.room.streams.lock().unwrap().len() > index)
            .await;
        self.room.streams.lock().unwrap()[index].clone()
    }

    /// Lets `turns` gated answers through.
    pub(super) fn release(&self, turns: usize) {
        self.model.gate.add_permits(turns);
    }

    /// The saved history as `role: content` lines, once it holds `count`.
    pub(super) async fn wait_history(&self, count: usize) -> Vec<String> {
        for _ in 0..300 {
            let history = self.history.history(KEY).await.unwrap();
            if history.len() >= count {
                return history
                    .iter()
                    .map(|m| format!("{:?}: {}", m.role, m.content))
                    .collect();
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("the history never held {count} messages");
    }

    async fn wait(&self, done: impl Fn() -> bool) {
        for _ in 0..300 {
            if done() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("the room never got there");
    }
}

/// The user message and the system lines of one request.
pub(super) fn asked(request: &[Message]) -> (String, String) {
    let user = request.last().unwrap().content.clone();
    let system = request
        .iter()
        .filter(|m| m.role == sintra_llm::Role::System)
        .map(|m| m.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    (user, system)
}
