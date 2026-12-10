//! The notes group: personal notes (`note.*`) and named lists (`list.*`),
//! stored per person in `sintra.db`.

mod list;
mod matching;
mod note;
mod store;
#[cfg(test)]
mod tests;

pub(crate) use list::{ListKind, ListTool};
pub(crate) use note::{NoteKind, NoteTool};
pub(crate) use store::PersonalStore;
