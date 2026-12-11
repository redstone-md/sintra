//! `/users`: people, guests and role rules of `acl.toml`, applied live.

use crate::domain::error::GatewayError;
use crate::domain::users::{
    AccessDto, CapabilityDto, RoleDto, RolesDto, RulesRequest, UnknownDto, UsersDto,
};
use sintra_identity::{
    AccessRequest, AclFile, AclStore, Assurance, Decision, GuestsEntry, PersonEntry, Principal,
    Role, ToolGate, UnknownAccount, UnknownAccounts,
};
use sintra_shared::{Locale, PrincipalId};
use std::sync::Arc;

/// User management for the owner.
pub struct UsersService {
    store: AclStore,
    gate: ToolGate,
    unknown: Arc<UnknownAccounts>,
    capabilities: Vec<CapabilityDto>,
}

impl UsersService {
    /// Creates the service. `gate` is the live gate `store` reloads;
    /// `capabilities` are what the role view checks.
    pub fn new(
        store: AclStore,
        gate: ToolGate,
        unknown: Arc<UnknownAccounts>,
        capabilities: Vec<CapabilityDto>,
    ) -> Self {
        Self {
            store,
            gate,
            unknown,
            capabilities,
        }
    }

    /// People, guests, role names and unlisted accounts.
    pub fn view(&self) -> Result<UsersDto, GatewayError> {
        let file = self.store.read()?;
        Ok(self.dto(file))
    }

    /// Adds a person, or updates `original`.
    pub fn save_person(
        &self,
        original: Option<&str>,
        person: PersonEntry,
    ) -> Result<UsersDto, GatewayError> {
        let person = normalized(person)?;
        let file = self.store.save_person(original, person)?;
        tracing::info!(person = ?original, "acl.toml person saved and applied");
        Ok(self.dto(file))
    }

    /// Removes a person.
    pub fn remove_person(&self, id: &str) -> Result<UsersDto, GatewayError> {
        let file = self.store.remove_person(id)?;
        tracing::info!(person = %id, "acl.toml person removed and applied");
        Ok(self.dto(file))
    }

    /// Sets or clears the guest roles.
    pub fn set_guests(&self, guests: Option<GuestsEntry>) -> Result<UsersDto, GatewayError> {
        let file = self.store.set_guests(guests)?;
        Ok(self.dto(file))
    }

    /// Re-reads the file after an edit by hand.
    pub fn reload(&self) -> Result<UsersDto, GatewayError> {
        let file = self.store.reload()?;
        tracing::info!("acl.toml reloaded");
        Ok(self.dto(file))
    }

    /// Drops an account from the unlisted list.
    pub fn dismiss(&self, account: &str) -> Result<(), GatewayError> {
        if self.unknown.forget(account) {
            Ok(())
        } else {
            Err(GatewayError::NotFound(format!(
                "no unlisted account {account}"
            )))
        }
    }

    /// The rules and what each role gets under them.
    pub fn roles(&self) -> Result<RolesDto, GatewayError> {
        let file = self.store.read()?;
        Ok(self.roles_dto(file))
    }

    /// Replaces the rules.
    pub fn set_rules(&self, request: RulesRequest) -> Result<RolesDto, GatewayError> {
        let file = self.store.set_rules(request.rules)?;
        tracing::info!("acl.toml rules saved and applied");
        Ok(self.roles_dto(file))
    }

    fn dto(&self, file: AclFile) -> UsersDto {
        let listed: Vec<&String> = file.people.iter().flat_map(|p| &p.accounts).collect();
        let unknown = self
            .unknown
            .list()
            .into_iter()
            .filter(|entry| !listed.contains(&&entry.account))
            .map(unknown_dto)
            .collect();
        UsersDto {
            path: self.store.path().display().to_string(),
            exists: self.store.exists(),
            roles: file.roles(),
            people: file.people,
            guests: file.guests,
            unknown,
        }
    }

    fn roles_dto(&self, file: AclFile) -> RolesDto {
        let roles = file
            .roles()
            .into_iter()
            .map(|name| RoleDto {
                people: file
                    .people
                    .iter()
                    .filter(|p| p.roles.contains(&name))
                    .map(|p| p.id.clone())
                    .collect(),
                guests: file
                    .guests
                    .as_ref()
                    .is_some_and(|g| g.roles.contains(&name)),
                access: self.access(&name),
                name,
            })
            .collect();
        RolesDto {
            rules: file.rules,
            roles,
            capabilities: self.capabilities.clone(),
        }
    }

    /// The live gate's decision for each capability, for someone holding
    /// only `role` on a verified account in a private chat.
    fn access(&self, role: &str) -> Vec<AccessDto> {
        let principal = Principal {
            id: PrincipalId::new(format!("role:{role}")),
            roles: vec![Role::new(role)],
            locale: Locale::En,
        };
        self.capabilities
            .iter()
            .map(|cap| {
                let decision = self.gate.check(&AccessRequest {
                    principal: &principal,
                    assurance: Assurance::Account,
                    capability: &cap.capability,
                    audience: 1,
                });
                AccessDto {
                    capability: cap.capability.clone(),
                    decision: match decision {
                        Decision::Allow => "allow",
                        Decision::Deny => "deny",
                        Decision::ConfirmInline | Decision::ConfirmOwner => "confirm",
                    },
                }
            })
            .collect()
    }
}

/// Trims the text fields and checks the time zone, which the identity
/// crate cannot.
fn normalized(mut person: PersonEntry) -> Result<PersonEntry, GatewayError> {
    let trim = |value: Option<String>| value.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty());
    person.id = person.id.trim().to_owned();
    person.name = trim(person.name);
    person.timezone = trim(person.timezone);
    person.accounts = person
        .accounts
        .into_iter()
        .map(|a| a.trim().to_owned())
        .collect();
    if let Some(zone) = &person.timezone
        && jiff::tz::TimeZone::get(zone).is_err()
    {
        return Err(GatewayError::InvalidConfig(format!(
            "time zone {zone:?} is not an IANA name such as Europe/Moscow"
        )));
    }
    Ok(person)
}

fn unknown_dto(entry: UnknownAccount) -> UnknownDto {
    let time = |secs: u64| {
        i64::try_from(secs)
            .ok()
            .and_then(|s| jiff::Timestamp::from_second(s).ok())
            .map(|t| t.to_string())
            .unwrap_or_default()
    };
    UnknownDto {
        first_seen: time(entry.first_seen),
        last_seen: time(entry.last_seen),
        account: entry.account,
        channel: entry.channel,
        name: entry.name,
        messages: entry.messages,
    }
}
