//! `message.send`: a message now, to a place the caller may reach.

use crate::application::access::{MESSAGE_OTHERS_CAPABILITY, require};
use crate::application::requester::Requester;
use crate::application::routes::{Recipient, reaches_platform, routes};
use crate::application::service::Scheduler;
use crate::domain::error::ScheduleError;
use crate::domain::target::{DeliverTo, Route, Spot};
use sintra_shared::{ChannelId, ConversationId, PrincipalId};

/// Longest message, in characters.
const MAX_CHARS: usize = 4000;

impl Scheduler {
    /// Sends `text` now. `to` is a `deliver_to` value for the caller
    /// (`here`, `dm`, `voice`, `telegram`, `discord`), a person id from
    /// `acl.toml`, or `<channel>:<conversation>`. Another person or another
    /// chat needs `message.others`. Returns the route that worked.
    pub async fn send(
        &self,
        requester: &Requester,
        to: &str,
        text: &str,
    ) -> Result<Route, ScheduleError> {
        let text = text.trim();
        if text.is_empty() || text.chars().count() > MAX_CHARS {
            return Err(ScheduleError::Invalid(format!(
                "the message must have 1 to {MAX_CHARS} characters"
            )));
        }
        let routes = self.message_routes(requester, to.trim())?;
        self.deliver(&routes, text)
            .await
            .ok_or_else(|| ScheduleError::Storage("no route accepted the message".into()))
    }

    fn message_routes(&self, requester: &Requester, to: &str) -> Result<Vec<Route>, ScheduleError> {
        let me = &requester.principal.id;
        let spot = Spot::from(requester.origin.as_ref());
        if let Ok(deliver_to) = to.parse::<DeliverTo>() {
            let recipient = Recipient {
                id: me,
                is_owner_role: requester.principal.has_role("owner"),
                asked_by_them: true,
                spot: &spot,
            };
            let routes = routes(&self.directory, &recipient, deliver_to);
            return if reaches_platform(&routes, deliver_to) {
                Ok(routes)
            } else {
                Err(ScheduleError::Invalid(format!(
                    "no {to} account to send to"
                )))
            };
        }
        if let Some((channel, conversation)) = to.split_once(':') {
            let route = Route::Chat {
                channel: ChannelId::new(channel),
                conversation: ConversationId::new(conversation),
            };
            let here = spot.channel.as_ref().is_some_and(|c| c.as_str() == channel)
                && spot
                    .conversation
                    .as_ref()
                    .is_some_and(|c| c.as_str() == conversation);
            if !here {
                require(&self.gate, requester, MESSAGE_OTHERS_CAPABILITY)?;
            }
            return Ok(vec![route]);
        }
        let person = PrincipalId::new(to);
        if &person != me {
            require(&self.gate, requester, MESSAGE_OTHERS_CAPABILITY)?;
        }
        if self.directory.person(&person).is_none() {
            return Err(ScheduleError::Invalid(format!("unknown target {to:?}")));
        }
        let empty = Spot::default();
        let recipient = Recipient {
            id: &person,
            is_owner_role: false,
            asked_by_them: false,
            spot: &empty,
        };
        let routes = routes(&self.directory, &recipient, DeliverTo::Dm);
        if routes.is_empty() {
            return Err(ScheduleError::Invalid(format!(
                "{to} has no account to write to"
            )));
        }
        Ok(routes)
    }
}
