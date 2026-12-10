//! Scheduler tools: `timer.*`, `alarm.*`, `reminder.*`, `schedule.task` and
//! `message.send`, over a [`Scheduler`]. The model resolves natural-language
//! times; the tools take absolute ISO 8601 times and durations.

mod args;
mod kind;

use crate::application::registry::ToolRegistry;
use crate::domain::tool::{Risk, Tool, ToolContext, ToolOutput};
use args::{covers, deliver_to, id, job_json, required, schedule, text};
use async_trait::async_trait;
use jiff::Timestamp;
use kind::{ALL, Kind};
use serde_json::{Value, json};
use sintra_llm::ToolSpec;
use sintra_scheduler::domain::when::duration_seconds;
use sintra_scheduler::{JobId, JobKind, Plan, Requester, ScheduleError, Scheduler};
use sintra_shared::{DomainError, PrincipalId};
use std::sync::Arc;

/// One scheduler tool.
struct ScheduleTool {
    kind: Kind,
    scheduler: Arc<Scheduler>,
}

impl ToolContext {
    /// The caller as the scheduler sees it.
    pub fn requester(&self) -> Requester {
        Requester {
            principal: self.principal.clone(),
            assurance: self.assurance,
            audience: self.audience,
            origin: self.origin.clone(),
        }
    }
}

impl ScheduleTool {
    async fn run(&self, who: &Requester, args: &Value) -> Result<Value, ScheduleError> {
        let scheduler = &self.scheduler;
        let now = Timestamp::now();
        match self.kind {
            Kind::TimerSet => {
                let seconds = duration_seconds(required(args, "duration")?)?;
                let name = text(args, "name").map(str::to_owned);
                let job = scheduler
                    .set_timer(who, seconds, name, deliver_to(args)?)
                    .await?;
                Ok(job_json(&job))
            }
            Kind::TimerList | Kind::AlarmList | Kind::ReminderList => {
                let jobs = scheduler.list(who, self.kind.job_kinds()).await?;
                Ok(Value::Array(jobs.iter().map(job_json).collect()))
            }
            Kind::TimerCancel | Kind::AlarmCancel | Kind::ReminderCancel => {
                self.cancel(who, args).await
            }
            Kind::AlarmSet => {
                let zone = scheduler.zone_for(who, text(args, "timezone"))?;
                let plan = Plan {
                    kind: JobKind::Alarm {
                        label: text(args, "label").map(str::to_owned),
                    },
                    schedule: args::alarm(args, &zone, now)?,
                    zone,
                    deliver_to: deliver_to(args)?,
                    recipient: None,
                };
                Ok(job_json(&scheduler.create(who, plan).await?))
            }
            Kind::ReminderSet | Kind::Task => {
                let zone = scheduler.zone_for(who, text(args, "timezone"))?;
                let kind = if self.kind == Kind::Task {
                    JobKind::Task {
                        prompt: required(args, "prompt")?.to_owned(),
                    }
                } else {
                    JobKind::Reminder {
                        text: required(args, "text")?.to_owned(),
                    }
                };
                let plan = Plan {
                    kind,
                    schedule: schedule(args, &zone, now)?,
                    zone,
                    deliver_to: deliver_to(args)?,
                    recipient: text(args, "for_person").map(PrincipalId::new),
                };
                Ok(job_json(&scheduler.create(who, plan).await?))
            }
            Kind::MessageSend => {
                let route = scheduler
                    .send(
                        who,
                        text(args, "to").unwrap_or("here"),
                        required(args, "text")?,
                    )
                    .await?;
                Ok(json!({"sent": true, "spoken": route.is_spoken()}))
            }
        }
    }

    /// Cancels by id, or a timer by name or the soonest one.
    async fn cancel(&self, who: &Requester, args: &Value) -> Result<Value, ScheduleError> {
        let jobs = self.scheduler.list(who, self.kind.job_kinds()).await?;
        let name = text(args, "name").map(str::to_lowercase);
        let target = jobs.iter().find(|job| match (id(args), &name, &job.kind) {
            (Some(id), _, _) => job.id == JobId(id),
            (None, Some(wanted), JobKind::Timer { name: Some(n), .. }) => {
                &n.to_lowercase() == wanted
            }
            (None, Some(_), _) => false,
            (None, None, _) => self.kind == Kind::TimerCancel,
        });
        let job = match target {
            Some(job) if covers(self.kind, job) => job.id,
            _ => return Err(ScheduleError::NotFound),
        };
        Ok(job_json(&self.scheduler.cancel(who, job).await?))
    }
}

#[async_trait]
impl Tool for ScheduleTool {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: self.kind.name().into(),
            description: self.kind.description(),
            parameters: self.kind.parameters(),
        }
    }

    fn capability(&self) -> &str {
        self.kind.name()
    }

    fn risk(&self) -> Risk {
        self.kind.risk()
    }

    async fn call(&self, ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        let result = self.run(&ctx.requester(), &args).await?;
        Ok(ToolOutput {
            content: result.to_string(),
            tainted: false,
        })
    }
}

/// Registers the scheduler tools over `scheduler`.
pub fn register_schedule(registry: &mut ToolRegistry, scheduler: Arc<Scheduler>) {
    for kind in ALL {
        registry.register(Arc::new(ScheduleTool {
            kind,
            scheduler: scheduler.clone(),
        }));
    }
}

#[cfg(test)]
mod tests;
