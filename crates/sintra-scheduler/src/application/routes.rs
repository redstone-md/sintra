//! Turns a job's `deliver_to` into routes to try in order: the requested
//! place first, then the recipient's direct messages.

use crate::domain::job::Job;
use crate::domain::target::{DeliverTo, Route, Spot};
use sintra_identity::Directory;
use sintra_shared::{ChannelId, PrincipalId};

/// Channel ids of the platforms `deliver_to` can name.
const TELEGRAM: &str = "telegram";
const DISCORD: &str = "discord";
/// Role whose accounts receive what the dashboard or the CLI schedules.
const OWNER_ROLE: &str = "owner";

/// Who a delivery is for and where it was asked.
pub(crate) struct Recipient<'a> {
    pub id: &'a PrincipalId,
    pub is_owner_role: bool,
    pub asked_by_them: bool,
    pub spot: &'a Spot,
}

impl<'a> Recipient<'a> {
    /// The recipient of `job`.
    pub(crate) fn of(job: &'a Job) -> Self {
        Self {
            id: &job.recipient,
            is_owner_role: job.owner.roles.iter().any(|r| r == OWNER_ROLE),
            asked_by_them: job.recipient == job.owner.id,
            spot: &job.spot,
        }
    }
}

/// The routes for `deliver_to`, best first, without repeats. Empty when the
/// recipient has no place Sintra can write to.
pub(crate) fn routes(
    directory: &Directory,
    to: &Recipient<'_>,
    deliver_to: DeliverTo,
) -> Vec<Route> {
    let spot = to.spot;
    let mine = to.asked_by_them;
    let mut out = Vec::new();
    match deliver_to {
        DeliverTo::Here if mine => {
            if let (Some(channel), Some(user), Some(room)) =
                (&spot.channel, &spot.sender, &spot.voice)
            {
                out.push(Route::Voice {
                    channel: channel.clone(),
                    room: Some(room.clone()),
                    user: user.clone(),
                });
            } else if let (Some(channel), Some(conversation)) = (&spot.channel, &spot.conversation)
            {
                out.push(Route::Chat {
                    channel: channel.clone(),
                    conversation: conversation.clone(),
                });
            }
        }
        DeliverTo::Here | DeliverTo::Dm => {}
        DeliverTo::Voice => {
            let discord = ChannelId::new(DISCORD);
            if let Some(user) = account_on(directory, to, &discord) {
                let room = spot
                    .voice
                    .clone()
                    .filter(|_| mine && spot.channel.as_ref() == Some(&discord));
                out.push(Route::Voice {
                    channel: discord,
                    room,
                    user,
                });
            }
        }
        DeliverTo::Telegram | DeliverTo::Discord => {
            let name = if deliver_to == DeliverTo::Telegram {
                TELEGRAM
            } else {
                DISCORD
            };
            let platform = ChannelId::new(name);
            match (&spot.channel, &spot.conversation) {
                (Some(channel), Some(conversation))
                    if mine && channel == &platform && spot.voice.is_none() =>
                {
                    out.push(Route::Chat {
                        channel: platform,
                        conversation: conversation.clone(),
                    });
                }
                _ => {
                    if let Some(user) = account_on(directory, to, &platform) {
                        out.push(Route::Direct {
                            channel: platform,
                            user,
                        });
                    }
                }
            }
        }
    }
    for route in direct_messages(directory, to) {
        if !out.contains(&route) {
            out.push(route);
        }
    }
    out
}

/// Whether the first route is on the platform `deliver_to` names, for
/// refusing a Telegram reminder to someone without a Telegram account.
pub(crate) fn reaches_platform(routes: &[Route], deliver_to: DeliverTo) -> bool {
    let wanted = match deliver_to {
        DeliverTo::Telegram => TELEGRAM,
        DeliverTo::Discord | DeliverTo::Voice => DISCORD,
        DeliverTo::Here | DeliverTo::Dm => return !routes.is_empty(),
    };
    routes.first().is_some_and(|route| {
        let channel = match route {
            Route::Chat { channel, .. }
            | Route::Direct { channel, .. }
            | Route::Voice { channel, .. } => channel,
        };
        channel.as_str() == wanted
    })
}

/// The recipient's account on `channel`: the sender's own when they asked
/// there, else the one `acl.toml` lists.
fn account_on(directory: &Directory, to: &Recipient<'_>, channel: &ChannelId) -> Option<String> {
    accounts(directory, to)
        .into_iter()
        .find(|(c, _)| c == channel)
        .map(|(_, user)| user)
}

/// Direct messages to every account of the recipient, the platform they
/// asked on first.
fn direct_messages(directory: &Directory, to: &Recipient<'_>) -> Vec<Route> {
    let mut accounts = accounts(directory, to);
    accounts.sort_by_key(|(channel, _)| Some(channel) != to.spot.channel.as_ref());
    accounts
        .into_iter()
        .map(|(channel, user)| Route::Direct { channel, user })
        .collect()
}

/// `(channel, user)` pairs of the recipient. A principal without a person
/// entry (the dashboard) is reached through the sender account it asked
/// from or, holding the owner role, through the owners' accounts.
fn accounts(directory: &Directory, to: &Recipient<'_>) -> Vec<(ChannelId, String)> {
    let mut out: Vec<(ChannelId, String)> = directory
        .accounts_of(to.id)
        .into_iter()
        .map(|a| (a.channel().clone(), a.user().to_owned()))
        .collect();
    if out.is_empty() && to.asked_by_them {
        if let (Some(channel), Some(user)) = (&to.spot.channel, &to.spot.sender) {
            out.push((channel.clone(), user.clone()));
        }
    }
    if out.is_empty() && to.asked_by_them && to.is_owner_role {
        for name in [TELEGRAM, DISCORD] {
            let channel = ChannelId::new(name);
            for user in directory.accounts_with_role(&channel, OWNER_ROLE) {
                out.push((channel.clone(), user));
            }
        }
    }
    out
}
