//! Rules for names the dashboard writes into `acl.toml`. Files edited by hand
//! may hold other ids; these rules apply only to new entries.

use crate::domain::acl_file::{PersonEntry, RuleEntry};
use crate::domain::error::PolicyError;

/// Longest person id or role name.
const MAX_ID: usize = 32;
/// Longest display name, in characters.
const MAX_NAME: usize = 64;

/// Whether `name` is a lowercase ASCII word with digits, `-` and `_`,
/// starting with a letter or digit.
fn simple(name: &str) -> bool {
    let mut chars = name.chars();
    let first_ok = chars
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    first_ok
        && name.len() <= MAX_ID
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// Checks the id of a new person.
pub fn check_person_id(id: &str) -> Result<(), PolicyError> {
    if simple(id) {
        return Ok(());
    }
    Err(PolicyError::Invalid(format!(
        "person id {id:?}: use 1 to {MAX_ID} lowercase letters, digits, - or _"
    )))
}

/// Checks a role name.
pub fn check_role(role: &str) -> Result<(), PolicyError> {
    if simple(role) {
        return Ok(());
    }
    Err(PolicyError::Invalid(format!(
        "role {role:?}: use 1 to {MAX_ID} lowercase letters, digits, - or _"
    )))
}

/// Checks the parts of a person entry that `acl.toml` parsing lets through.
pub fn check_person(person: &PersonEntry) -> Result<(), PolicyError> {
    person.roles.iter().try_for_each(|role| check_role(role))?;
    if person
        .name
        .as_deref()
        .is_some_and(|name| name.chars().count() > MAX_NAME)
    {
        return Err(PolicyError::Invalid(format!(
            "name: at most {MAX_NAME} characters"
        )));
    }
    Ok(())
}

/// Checks the roles of each rule and that it allows something.
pub fn check_rules(rules: &[RuleEntry]) -> Result<(), PolicyError> {
    for (index, rule) in rules.iter().enumerate() {
        if rule.roles.is_empty() || rule.allow.is_empty() {
            return Err(PolicyError::Invalid(format!(
                "rule {}: name at least one role and one capability",
                index + 1
            )));
        }
        rule.roles.iter().try_for_each(|role| check_role(role))?;
        if rule.allow.iter().any(|pattern| pattern.trim().is_empty()) {
            return Err(PolicyError::Invalid(format!(
                "rule {}: a capability is empty",
                index + 1
            )));
        }
    }
    Ok(())
}
