//! Turns a watch starts. A watch asked in a chat or a voice room gets a turn
//! queued in that conversation, after the one running there, as the watch's
//! creator; its answer is written or spoken like any other. A watch made
//! from the dashboard or the CLI has no conversation: its answer goes to the
//! creator's direct messages.

use super::{ChannelHost, Job};
use crate::application::lanes::Admission;
use crate::application::tasks::AgentTasks;
use async_trait::async_trait;
use sintra_channels::{ConversationKind, InboundEvent, Modality, VoiceMeta};
use sintra_identity::Assurance;
use sintra_scheduler::{Requester, TaskPort, TaskRun, WatchRun, WatchTurns};
use sintra_shared::{DomainError, Origin};

#[async_trait]
impl WatchTurns for ChannelHost {
    async fn start(&self, run: WatchRun) -> Result<(), DomainError> {
        match run.origin.clone() {
            Some(origin) => self.queue_watch(run, origin),
            None => {
                let host = self.clone();
                tokio::spawn(async move { host.direct_watch(run).await });
                Ok(())
            }
        }
    }
}

impl ChannelHost {
    /// Queues the watch's note as a proactive turn of its conversation.
    fn queue_watch(&self, run: WatchRun, origin: Origin) -> Result<(), DomainError> {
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
            sender_name: format!("watch #{}", run.watch),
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
            kind: "watch".into(),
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
    /// creator's direct messages.
    async fn direct_watch(&self, run: WatchRun) {
        let commands = &self.inner.commands;
        let Some(scheduler) = commands.scheduler() else {
            tracing::warn!(watch = %run.watch, "no scheduler to deliver a watch answer");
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
                tracing::warn!(watch = %run.watch, error = %error.message(), "a watch turn failed");
                return;
            }
        };
        if let Err(error) = scheduler.send(&requester, "dm", &answer).await {
            tracing::warn!(watch = %run.watch, %error, "cannot deliver a watch answer");
        }
    }
}
