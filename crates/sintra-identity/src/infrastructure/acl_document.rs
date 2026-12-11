//! Edits the text of `acl.toml` in place. Only values that change are
//! rewritten, so the owner's comments and layout around them survive.

use crate::domain::acl_file::{PersonEntry, RuleEntry};
use crate::domain::assurance::Assurance;
use crate::domain::error::PolicyError;
use crate::domain::policy::Confirm;
use sintra_shared::Locale;
use toml_edit::{Array, ArrayOfTables, DocumentMut, Item, Table, Value};

/// Arrays longer than this are written one item per line.
const INLINE_ITEMS: usize = 4;

/// A parsed `acl.toml` that keeps its formatting.
pub struct AclDocument {
    doc: DocumentMut,
}

impl AclDocument {
    /// Parses the text; only TOML syntax is checked here.
    pub fn parse(text: &str) -> Result<Self, PolicyError> {
        text.parse::<DocumentMut>()
            .map(|doc| Self { doc })
            .map_err(|e| PolicyError::Parse(e.to_string()))
    }

    /// The edited text.
    pub fn text(&self) -> String {
        self.doc.to_string()
    }

    /// Adds `person`, or updates the entry whose id is `original`.
    pub fn upsert_person(
        &mut self,
        original: Option<&str>,
        person: &PersonEntry,
    ) -> Result<(), PolicyError> {
        let people = self.tables("people")?;
        let Some(original) = original else {
            let mut table = Table::new();
            write_person(&mut table, person);
            people.push(table);
            return Ok(());
        };
        let table = people
            .iter_mut()
            .find(|table| id_of(table) == Some(original))
            .ok_or_else(|| PolicyError::UnknownPerson(original.to_owned()))?;
        write_person(table, person);
        Ok(())
    }

    /// Removes the person `id`.
    pub fn remove_person(&mut self, id: &str) -> Result<(), PolicyError> {
        let people = self.tables("people")?;
        let index = people
            .iter()
            .position(|table| id_of(table) == Some(id))
            .ok_or_else(|| PolicyError::UnknownPerson(id.to_owned()))?;
        people.remove(index);
        Ok(())
    }

    /// Sets the guest roles; `None` removes `[guests]`, so strangers are ignored.
    pub fn set_guests(&mut self, roles: Option<&[String]>) {
        let Some(roles) = roles else {
            self.doc.remove("guests");
            return;
        };
        match self.doc.get_mut("guests").and_then(Item::as_table_mut) {
            Some(table) => set_strings(table, "roles", roles, true),
            None => {
                let mut table = Table::new();
                set_strings(&mut table, "roles", roles, true);
                self.doc.insert("guests", Item::Table(table));
            }
        }
    }

    /// Replaces the rules. Rules keep their place by index, so a comment
    /// above the third rule stays above the third rule.
    pub fn set_rules(&mut self, rules: &[RuleEntry]) -> Result<(), PolicyError> {
        let tables = self.tables("rules")?;
        while tables.len() > rules.len() {
            tables.remove(tables.len() - 1);
        }
        for (index, rule) in rules.iter().enumerate() {
            match tables.get_mut(index) {
                Some(table) => write_rule(table, rule),
                None => {
                    let mut table = Table::new();
                    write_rule(&mut table, rule);
                    tables.push(table);
                }
            }
        }
        Ok(())
    }

    fn tables(&mut self, key: &str) -> Result<&mut ArrayOfTables, PolicyError> {
        self.doc
            .entry(key)
            .or_insert(Item::ArrayOfTables(ArrayOfTables::new()))
            .as_array_of_tables_mut()
            .ok_or_else(|| PolicyError::Parse(format!("{key} must be written as [[{key}]]")))
    }
}

fn id_of(table: &Table) -> Option<&str> {
    table.get("id").and_then(Item::as_str)
}

fn write_person(table: &mut Table, person: &PersonEntry) {
    set_str(table, "id", Some(&person.id), None);
    set_str(table, "name", person.name.as_deref(), None);
    set_strings(table, "roles", &person.roles, true);
    set_str(table, "locale", person.locale.map(locale_word), None);
    set_str(table, "timezone", person.timezone.as_deref(), None);
    set_strings(table, "accounts", &person.accounts, false);
}

fn write_rule(table: &mut Table, rule: &RuleEntry) {
    set_strings(table, "roles", &rule.roles, true);
    set_strings(table, "allow", &rule.allow, true);
    let assurance = assurance_word(rule.min_assurance);
    set_str(table, "min_assurance", Some(assurance), Some("room"));
    set_str(
        table,
        "confirm",
        Some(confirm_word(rule.confirm)),
        Some("none"),
    );
    let current = table.get("max_audience").and_then(Item::as_integer);
    let wanted = rule.max_audience.and_then(|n| i64::try_from(n).ok());
    if current != wanted {
        match wanted {
            Some(n) => replace(table, "max_audience", Value::from(n)),
            None => {
                table.remove("max_audience");
            }
        }
    }
}

/// Sets a string key unless it already holds `wanted`. A key missing from
/// the file counts as `default`, so defaults are not written out.
fn set_str(table: &mut Table, key: &str, wanted: Option<&str>, default: Option<&str>) {
    let current = table.get(key).and_then(Item::as_str).or(default);
    if current == wanted {
        return;
    }
    match wanted {
        Some(text) => replace(table, key, Value::from(text)),
        None => {
            table.remove(key);
        }
    }
}

/// Sets a string array unless it already holds `wanted`; an empty list
/// removes the key unless `keep_empty`.
fn set_strings(table: &mut Table, key: &str, wanted: &[String], keep_empty: bool) {
    let current: Option<Vec<&str>> = table
        .get(key)
        .and_then(Item::as_array)
        .and_then(|array| array.iter().map(Value::as_str).collect());
    let same = current.is_some_and(|current| {
        current.len() == wanted.len() && current.iter().zip(wanted).all(|(a, b)| *a == b)
    });
    if same {
        return;
    }
    if wanted.is_empty() && !keep_empty {
        table.remove(key);
        return;
    }
    let mut array: Array = wanted.iter().map(String::as_str).collect();
    if wanted.len() > INLINE_ITEMS {
        for item in array.iter_mut() {
            item.decor_mut().set_prefix("\n  ");
        }
        array.set_trailing_comma(true);
        array.set_trailing("\n");
    }
    replace(table, key, Value::Array(array));
}

/// Puts `value` under `key`, keeping a comment that followed the old value.
fn replace(table: &mut Table, key: &str, mut value: Value) {
    if let Some(Item::Value(old)) = table.get_mut(key) {
        *value.decor_mut() = old.decor().clone();
        *old = value;
        return;
    }
    table.insert(key, Item::Value(value));
}

fn locale_word(locale: Locale) -> &'static str {
    match locale {
        Locale::Ru => "ru",
        Locale::En => "en",
    }
}

fn assurance_word(assurance: Assurance) -> &'static str {
    match assurance {
        Assurance::Room => "room",
        Assurance::Voiceprint => "voiceprint",
        Assurance::Account => "account",
    }
}

fn confirm_word(confirm: Confirm) -> &'static str {
    match confirm {
        Confirm::None => "none",
        Confirm::Inline => "inline",
        Confirm::Owner => "owner",
    }
}
