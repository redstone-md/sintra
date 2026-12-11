//! Who is behind a platform account: the `[[people]]` and `[guests]` of `acl.toml`.

use crate::domain::account::Account;
use crate::domain::principal::{OWNER_ROLE, Principal, Role};
use sintra_shared::{ChannelId, Locale, PrincipalId};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Prefix of principal ids made for guests, so a guest never shares an id
/// with a listed person.
pub const GUEST_PREFIX: &str = "guest:";

/// A listed person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    /// Stable id across channels, such as `alex`.
    pub id: PrincipalId,
    /// How Sintra calls the person on the dashboard and in shared rooms,
    /// such as «Лёша»; `None` shows the id or the platform's display name.
    pub name: Option<String>,
    /// Granted roles.
    pub roles: Vec<Role>,
    /// Preferred reply language; `None` follows each message.
    pub locale: Option<Locale>,
    /// IANA time zone for reminders and alarms, such as `Europe/Moscow`;
    /// `None` uses `[scheduler] timezone`.
    pub timezone: Option<String>,
}

/// One version of the people and accounts.
#[derive(Debug, Clone, Default)]
struct Entries {
    people: Vec<Person>,
    accounts: HashMap<Account, usize>,
    guest_roles: Option<Vec<Role>>,
}

/// Maps channel accounts to principals.
///
/// Clones share one set of entries, so [`replace`](Self::replace) after the
/// dashboard saves `acl.toml` reaches the channel host, the scheduler and
/// the gateway without a restart. Each call reads one consistent version.
#[derive(Debug, Clone, Default)]
pub struct Directory {
    entries: Arc<RwLock<Arc<Entries>>>,
}

impl Directory {
    /// An empty directory: every sender is unknown.
    pub fn new() -> Self {
        Self::default()
    }

    fn current(&self) -> Arc<Entries> {
        // A poisoned lock only means a reader panicked; the entries are intact.
        self.entries
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    fn change(&self, edit: impl FnOnce(&mut Entries)) {
        let mut guard = self.entries.write().unwrap_or_else(|e| e.into_inner());
        edit(Arc::make_mut(&mut guard));
    }

    /// Makes every clone of this directory see the entries of `other`.
    pub fn replace(&self, other: &Directory) {
        let next = other.current();
        *self.entries.write().unwrap_or_else(|e| e.into_inner()) = next;
    }

    /// Adds a person with their accounts. Validation of repeats happens in
    /// [`Acl`](crate::Acl); here a later account entry replaces an earlier one.
    pub fn add_person(&mut self, person: Person, accounts: impl IntoIterator<Item = Account>) {
        self.change(|entries| {
            let index = entries.people.len();
            entries.people.push(person);
            for account in accounts {
                entries.accounts.insert(account, index);
            }
        });
    }

    /// Lets unknown senders in with these roles.
    pub fn allow_guests(&mut self, roles: Vec<Role>) {
        self.change(|entries| entries.guest_roles = Some(roles));
    }

    /// Whether an account is listed.
    pub fn knows(&self, account: &Account) -> bool {
        self.current().accounts.contains_key(account)
    }

    /// The locale `acl.toml` sets for a listed account, if any.
    pub fn locale(&self, channel: &ChannelId, sender: &str) -> Option<Locale> {
        let account = Account::new(channel.clone(), sender);
        let entries = self.current();
        entries
            .accounts
            .get(&account)
            .and_then(|&i| entries.people[i].locale)
    }

    /// The name `acl.toml` gives the person behind a listed account, if any.
    pub fn name(&self, channel: &ChannelId, sender: &str) -> Option<String> {
        let account = Account::new(channel.clone(), sender);
        let entries = self.current();
        entries
            .accounts
            .get(&account)
            .and_then(|&i| entries.people[i].name.clone())
    }

    /// User ids on `channel` of listed people holding `role`, for example the
    /// owner's Discord account that voice auto-join follows.
    pub fn accounts_with_role(&self, channel: &ChannelId, role: &str) -> Vec<String> {
        let entries = self.current();
        let mut ids: Vec<String> = entries
            .accounts
            .iter()
            .filter(|&(account, &i)| {
                account.channel() == channel
                    && entries.people[i].roles.iter().any(|r| r.as_str() == role)
            })
            .map(|(account, _)| account.user().to_owned())
            .collect();
        ids.sort();
        ids
    }

    /// Every listed person, in file order.
    pub fn people(&self) -> Vec<Person> {
        self.current().people.clone()
    }

    /// The listed person with principal id `id`.
    pub fn person(&self, id: &PrincipalId) -> Option<Person> {
        self.current().people.iter().find(|p| &p.id == id).cloned()
    }

    /// The accounts of the person `id`, ordered by channel then user id.
    pub fn accounts_of(&self, id: &PrincipalId) -> Vec<Account> {
        let entries = self.current();
        let mut accounts: Vec<Account> = entries
            .accounts
            .iter()
            .filter(|&(_, &i)| &entries.people[i].id == id)
            .map(|(account, _)| account.clone())
            .collect();
        accounts.sort_by(|a, b| (a.channel(), a.user()).cmp(&(b.channel(), b.user())));
        accounts
    }

    /// The first listed person with the `owner` role, if any.
    pub fn owner(&self) -> Option<Person> {
        self.current()
            .people
            .iter()
            .find(|p| p.roles.iter().any(|r| r.as_str() == OWNER_ROLE))
            .cloned()
    }

    /// The principal of the dashboard and `sintra chat`, which only the
    /// owner reaches: the owner of `acl.toml`, so their memory and context
    /// are the same as on their channel accounts, or `fallback` with the
    /// `owner` role when no person has it. `message_locale` is used when the
    /// owner sets no locale.
    pub fn owner_principal(&self, fallback: &str, message_locale: Locale) -> Principal {
        match self.owner() {
            Some(person) => Principal {
                id: person.id,
                roles: person.roles,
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
        let entries = self.current();
        if let Some(person) = entries.accounts.get(&account).map(|&i| &entries.people[i]) {
            return Some(Principal {
                id: person.id.clone(),
                roles: person.roles.clone(),
                locale: person.locale.unwrap_or(message_locale),
            });
        }
        entries.guest_roles.as_ref().map(|roles| Principal {
            id: PrincipalId::new(format!("{GUEST_PREFIX}{channel}:{sender}")),
            roles: roles.clone(),
            locale: message_locale,
        })
    }
}
