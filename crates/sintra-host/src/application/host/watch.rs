//! Turns nobody asked for just now: a watch noticed a change, or a game
//! (Lichess) needs a move. A turn for a chat or a voice room is queued in
//! that conversation, after the one running there, as the person it runs
//! for; its answer is written or spoken like any other. Without a
//! conversation (the dashboard, the CLI) the answer goes to that person's
//! direct messages.

use super::{ChannelHost, Job};
use crate::application::lanes::Admission;
use crate::application::tasks::AgentTasks;
use async_trait::async_trait;
use sintra_channels::{ConversationKind, InboundEvent, Modality, VoiceMeta};
use sintra_identity::{Assurance, Principal};
use sintra_scheduler::{Requester, TaskPort, TaskRun, WatchRun, WatchTurns};
use sintra_shared::{DomainError, Origin};

/// A turn nobody asked for just now.
#[derive(Debug, Clone)]
pub struct ProactiveTurn {
    /// Who the turn runs as.
    pub principal: Principal,
    /// People who will read or hear the answer.
    pub audience: usize,
    /// The conversation to answer in; `None` answers in the principal's
    /// direct messages.
    pub origin: Option<Origin>,
    /// How the history names the note's sender, such as `watch #3`, so it
    /// shows nobody in the room said it.
    pub sender_name: String,
    /// What started it, for metrics and logs: `watch`, `lichess`.
    pub kind: &'static str,
    /// The note the agent answers.
    pub note: String,
}

#[async_trait]
impl WatchTurns for ChannelHost {
    async fn start(&self, run: WatchRun) -> Result<(), DomainError> {
        self.start_proactive(ProactiveTurn {
            principal: run.principal,
            audience: run.audience,
            origin: run.origin,
            sender_name: format!("watch #{}", run.watch),
            kind: "watch",
            note: run.note,
        })
    }
}

impl ChannelHost {
    /// Queues `turn` in its conversation, or answers it in direct messages.
    pub fn start_proactive(&self, turn: ProactiveTurn) -> Result<(), DomainError> {
        match turn.origin.clone() {
            Some(origin) => self.queue_proactive(turn, origin),
            None => {
                let host = self.clone();
                tokio::spawn(async move { host.direct_turn(turn).await });
                Ok(())
            }
        }
    }

    /// Queues the note as a proactive turn of its conversation.
    fn queue_proactive(&self, run: ProactiveTurn, origin: Origin) -> Result<(), DomainError> {
        let spoken = origin.voice.is_some();
        let kind = match run.audience {
            0 | 1 => ConversationKind::Direct,
            members => ConversationKind::Group {
                members: Some(members),
            },
        };
        let event = InboundEvent {
            channel: origin.channel,
            conversation: origin.conversation,
            kind,
            sender: origin.sender,
            // The voice request reads "[watch #3] …", so the history shows
            // nobody in the room said it.
            sender_name: run.sender_name,
            text: run.note,
            modality: if spoken {
                Modality::Voice
            } else {
                Modality::Text
            },
            voice: spoken.then_some(VoiceMeta {
                locale: run.principal.locale,
                addressed: true,
                room_size: run.audience,
                present: Vec::new(),
                earlier: Vec::new(),
            }),
            reply_handle: origin.voice,
        };
        let key = Self::history_key(&event.channel, &event.conversation);
        let job = Job {
            principal: run.principal,
            event,
            proactive: true,
            arrived: std::time::Instant::now(),
        };
        sintra_metrics::emit(sintra_metrics::Activity::Job {
            kind: run.kind.into(),
        });
        match self.inner.lanes.admit(&key, job) {
            Admission::Run(job) => {
                self.run_lane(key, job);
                Ok(())
            }
            Admission::Queued => Ok(()),
            Admission::Full { .. } => Err(DomainError::unavailable("the conversation is busy")),
        }
    }

    /// Answers the note with a fresh history and sends the answer to the
    /// principal's direct messages.
    async fn direct_turn(&self, run: ProactiveTurn) {
        let commands = &self.inner.commands;
        let Some(scheduler) = commands.scheduler() else {
            tracing::warn!(
                kind = run.kind,
                "no scheduler to deliver a proactive answer"
            );
            return;
        };
        let requester = Requester {
            principal: run.principal.clone(),
            assurance: Assurance::Account,
            audience: run.audience,
            origin: None,
        };
        let task = TaskRun {
            principal: run.principal,
            audience: run.audience,
            origin: None,
            prompt: run.note,
        };
        let answer = match AgentTasks::new(commands.clone()).run(task).await {
            Ok(answer) if !answer.trim().is_empty() => answer,
            Ok(_) => return,
            Err(error) => {
                tracing::warn!(kind = run.kind, error = %error.message(), "a proactive turn failed");
                return;
            }
        };
        if let Err(error) = scheduler.send(&requester, "dm", &answer).await {
            tracing::warn!(kind = run.kind, %error, "cannot deliver a proactive answer");
        }
    }
}
