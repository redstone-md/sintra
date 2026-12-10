//! `list.add`, `list.show`, `list.remove` and `list.clear`: named personal
//! lists such as the shopping list.

use super::matching::find;
use super::store::{List, MAX_ITEMS, PersonalStore};
use crate::builtin::common::args;
use crate::builtin::common::say::phrase;
use crate::domain::tool::{Risk, Tool, ToolContext, ToolOutput};
use async_trait::async_trait;
use serde_json::{Value, json};
use sintra_llm::ToolSpec;
use sintra_shared::{DomainError, Locale};

/// Longest item.
const MAX_ITEM_CHARS: usize = 200;

/// Which list tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ListKind {
    /// `list.add`.
    Add,
    /// `list.show`.
    Show,
    /// `list.remove`.
    Remove,
    /// `list.clear`.
    Clear,
}

impl ListKind {
    fn name(self) -> &'static str {
        match self {
            Self::Add => "list.add",
            Self::Show => "list.show",
            Self::Remove => "list.remove",
            Self::Clear => "list.clear",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Add => {
                "Add items to one of the user's named lists, creating it if needed: \
                 \"добавь молоко в список покупок\" → list \"покупки\", items [\"молоко\"]. \
                 Give each item in its dictionary form, one per entry."
            }
            Self::Show => {
                "Read a list of the user's, or without a list name the names of all their lists."
            }
            Self::Remove => "Remove items from one of the user's lists (bought, done).",
            Self::Clear => "Empty and delete one of the user's lists.",
        }
    }

    fn parameters(self) -> Value {
        let list = json!({
            "type": "string",
            "description": "Short list name in the user's language: \"покупки\", \"дела\", \"shopping\""
        });
        let items = json!({ "type": "array", "items": { "type": "string" }, "minItems": 1 });
        match self {
            Self::Add | Self::Remove => json!({
                "type": "object",
                "properties": { "list": list, "items": items },
                "required": ["list", "items"],
                "additionalProperties": false
            }),
            Self::Show => json!({
                "type": "object",
                "properties": { "list": list },
                "additionalProperties": false
            }),
            Self::Clear => json!({
                "type": "object",
                "properties": { "list": list },
                "required": ["list"],
                "additionalProperties": false
            }),
        }
    }
}

/// One list tool.
pub(crate) struct ListTool {
    kind: ListKind,
    store: PersonalStore,
}

impl ListTool {
    /// Creates the tool over the personal store.
    pub(crate) fn new(kind: ListKind, store: PersonalStore) -> Self {
        Self { kind, store }
    }

    async fn run(&self, ctx: &ToolContext, args: &Value) -> Result<String, DomainError> {
        let (person, locale) = (&ctx.principal.id, ctx.principal.locale);
        let Some(name) = args::optional_text(args, "list") else {
            return Ok(overview(&self.store.lists(person).await?, locale));
        };
        let (key, mut list) = self.store.list(person, name).await?;
        let items = args::texts(args, "items");
        let text = match self.kind {
            ListKind::Show => contents(&list, locale),
            ListKind::Add => {
                if items
                    .iter()
                    .any(|item| item.chars().count() > MAX_ITEM_CHARS)
                {
                    return Err(DomainError::invalid("an item is too long"));
                }
                let new: Vec<String> = items
                    .into_iter()
                    .filter(|item| find(list.items.iter().map(String::as_str), item).is_none())
                    .collect();
                if list.items.len() + new.len() > MAX_ITEMS {
                    return Err(DomainError::invalid("the list is full"));
                }
                list.items.extend(new.iter().cloned());
                let added = phrase("added", "добавлено").get(locale);
                format!(
                    "«{}»: {added} {}. {}",
                    list.name,
                    join(&new, locale),
                    count(&list, locale)
                )
            }
            ListKind::Remove => {
                let (mut removed, mut missing) = (Vec::new(), Vec::new());
                for item in items {
                    match find(list.items.iter().map(String::as_str), &item) {
                        Some(index) => removed.push(list.items.remove(index)),
                        None => missing.push(item),
                    }
                }
                let mut text = format!(
                    "«{}»: {} {}.",
                    list.name,
                    phrase("removed", "удалено").get(locale),
                    join(&removed, locale)
                );
                if !missing.is_empty() {
                    let label = phrase("Not on the list", "Нет в списке").get(locale);
                    text.push_str(&format!(" {label}: {}.", missing.join(", ")));
                }
                format!("{text} {}", count(&list, locale))
            }
            ListKind::Clear => {
                let cleared = list.items.len();
                list.items.clear();
                let done = phrase("cleared, items removed", "очищен, удалено пунктов").get(locale);
                format!("«{}»: {done}: {cleared}.", list.name)
            }
        };
        if self.kind != ListKind::Show {
            self.store.save_list(person, &key, &list).await?;
        }
        Ok(text)
    }
}

fn join(items: &[String], locale: Locale) -> String {
    if items.is_empty() {
        phrase("nothing new", "ничего нового").get(locale).into()
    } else {
        items.join(", ")
    }
}

fn count(list: &List, locale: Locale) -> String {
    let label = phrase("Items now", "Теперь пунктов").get(locale);
    format!("{label}: {}.", list.items.len())
}

fn contents(list: &List, locale: Locale) -> String {
    if list.items.is_empty() {
        let empty = phrase("is empty", "пуст").get(locale);
        let noun = phrase("List", "Список").get(locale);
        return format!("{noun} «{}» {empty}.", list.name);
    }
    format!(
        "«{}» ({}): {}.",
        list.name,
        list.items.len(),
        list.items.join(", ")
    )
}

fn overview(lists: &[(String, List)], locale: Locale) -> String {
    if lists.is_empty() {
        return phrase("No lists yet.", "Списков пока нет.")
            .get(locale)
            .into();
    }
    let names: Vec<String> = lists
        .iter()
        .map(|(_, list)| format!("«{}» ({})", list.name, list.items.len()))
        .collect();
    format!(
        "{}: {}.",
        phrase("Lists", "Списки").get(locale),
        names.join(", ")
    )
}

#[async_trait]
impl Tool for ListTool {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: self.kind.name().into(),
            description: self.kind.description().into(),
            parameters: self.kind.parameters(),
        }
    }

    fn capability(&self) -> &str {
        self.kind.name()
    }

    fn risk(&self) -> Risk {
        match self.kind {
            ListKind::Show => Risk::Read,
            _ => Risk::Act,
        }
    }

    async fn call(&self, ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        if self.kind != ListKind::Show && args::optional_text(&args, "list").is_none() {
            return Err(DomainError::invalid("list is required"));
        }
        Ok(ToolOutput {
            content: self.run(ctx, &args).await?,
            tainted: false,
        })
    }
}
