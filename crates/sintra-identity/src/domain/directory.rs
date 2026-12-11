//! Who is behind a platform account: the `[[people]]` and `[guests]` of `acl.toml`.

use crate::domain::account::Account;
use crate::domain::principal::{OWNER_ROLE, Principal, Role};
use sintra_shared::{ChannelId, Locale, PrincipalId};
use std::collections::HashMap;

/// Prefix of principal ids made for guests, so a guest never shares an id
/// with a listed person.
pub const GUEST_PREFIX: &str = "guest:";

/// A listed person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    /// Stable id across channels, such as `alex`.
    pub id: PrincipalId,
    /// How Sintra calls the person in shared rooms, such as «Лёша»; `None`
    /// uses the platform's display name.
    pub name: Option<String>,
    /// Granted roles.
    pub roles: Vec<Role>,
    /// Preferred reply language; `None` follows each message.
    pub locale: Option<Locale>,
    /// IANA time zone for reminders and alarms, such as `Europe/Moscow`;
    /// `None` uses `[scheduler] timezone`.
    pub timezone: Option<String>,
}

/// Maps channel accounts to principals.
#[derive(Debug, Clone, Default)]
pub struct Directory {
    people: Vec<Person>,
    accounts: HashMap<Account, usize>,
    guest_roles: Option<Vec<Role>>,
}

impl Directory {
    /// An empty directory: every sender is unknown.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a person with their accounts. Validation of repeats happens in
    /// [`Acl`](crate::Acl); here a later account entry replaces an earlier one.
    pub fn add_person(&mut self, person: Person, accounts: impl IntoIterator<Item = Account>) {
        let index = self.people.len();
        self.people.push(person);
        for account in accounts {
            self.accounts.insert(account, index);
        }
    }

    /// Lets unknown senders in with these roles.
    pub fn allow_guests(&mut self, roles: Vec<Role>) {
        self.guest_roles = Some(roles);
    }

    /// Whether an account is listed.
    pub fn knows(&self, account: &Account) -> bool {
        self.accounts.contains_key(account)
    }

    /// The locale `acl.toml` sets for a listed account, if any.
    pub fn locale(&self, channel: &ChannelId, sender: &str) -> Option<Locale> {
        let account = Account::new(channel.clone(), sender);
        self.accounts
            .get(&account)
            .and_then(|&i| self.people[i].locale)
    }

    /// The name `acl.toml` gives the person behind a listed account, if any.
    pub fn name(&self, channel: &ChannelId, sender: &str) -> Option<&str> {
        let account = Account::new(channel.clone(), sender);
        self.accounts
            .get(&account)
            .and_then(|&i| self.people[i].name.as_deref())
    }

    /// User ids on `channel` of listed people holding `role`, for example the
    /// owner's Discord account that voice auto-join follows.
    pub fn accounts_with_role(&self, channel: &ChannelId, role: &str) -> Vec<String> {
        let mut ids: Vec<String> = self
            .accounts
            .iter()
            .filter(|&(account, &i)| {
                account.channel() == channel
                    && self.people[i].roles.iter().any(|r| r.as_str() == role)
            })
            .map(|(account, _)| account.user().to_owned())
            .collect();
        ids.sort();
        ids
    }

    /// Every listed person, in file order.
    pub fn people(&self) -> &[Person] {
        &self.people
    }

    /// The listed person with principal id `id`.
    pub fn person(&self, id: &PrincipalId) -> Option<&Person> {
        self.people.iter().find(|p| &p.id == id)
    }

    /// The accounts of the person `id`, ordered by channel then user id.
    pub fn accounts_of(&self, id: &PrincipalId) -> Vec<Account> {
        let mut accounts: Vec<Account> = self
            .accounts
            .iter()
            .filter(|&(_, &i)| &self.people[i].id == id)
            .map(|(account, _)| account.clone())
            .collect();
        accounts.sort_by(|a, b| (a.channel(), a.user()).cmp(&(b.channel(), b.user())));
        accounts
    }

    /// The first listed person with the `owner` role, if any.
    pub fn owner(&self) -> Option<&Person> {
        self.people
            .iter()
            .find(|p| p.roles.iter().any(|r| r.as_str() == OWNER_ROLE))
    }

    /// The principal of the dashboard and `sintra chat`, which only the
    /// owner reaches: the owner of `acl.toml`, so their memory and context
    /// are the same as on their channel accounts, or `fallback` with the
    /// `owner` role when no person has it. `message_locale` is used when the
    /// owner sets no locale.
    pub fn owner_principal(&self, fallback: &str, message_locale: Locale) -> Principal {
        match self.owner() {
            Some(person) => Principal {
                id: person.id.clone(),
                roles: person.roles.clone(),
                locale: person.locale.unwrap_or(message_locale),
            },
            None => Principal {
                id: PrincipalId::new(fallback),
                roles: vec![Role::new(OWNER_ROLE)],
                locale: message_locale,
            },
        }
    }

    /// The principal behind `sender` on `channel`: a listed person, a guest
    /// (`guest:<channel>:<sender>`) when `[guests]` is set, or `None`.
    /// `message_locale` is used when the person sets no locale.
    pub fn resolve(
        &self,
        channel: &ChannelId,
        sender: &str,
        message_locale: Locale,
    ) -> Option<Principal> {
        let account = Account::new(channel.clone(), sender);
        if let Some(person) = self.accounts.get(&account).map(|&i| &self.people[i]) {
            return Some(Principal {
                id: person.id.clone(),
                roles: person.roles.clone(),
                locale: person.locale.unwrap_or(message_locale),
            });
        }
        self.guest_roles.as_ref().map(|roles| Principal {
            id: PrincipalId::new(format!("{GUEST_PREFIX}{channel}:{sender}")),
            roles: roles.clone(),
            locale: message_locale,
        })
    }
}
