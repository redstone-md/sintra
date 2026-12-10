//! A BM25 index of hidden tools in an in-memory SQLite FTS5 table.

use crate::domain::error::McpError;
use rusqlite::{Connection, params};
use std::sync::{Mutex, PoisonError};

/// Most words of a query used for matching.
const MAX_TERMS: usize = 12;

/// A tool as the index sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexedTool {
    /// Registry name.
    pub name: String,
    /// Description from the server.
    pub description: String,
}

/// Rebuilt only when the tool lists change, which is rare; searched on
/// every `tools.search` call.
pub struct ToolIndex {
    state: Mutex<(Connection, Option<u64>)>,
}

impl ToolIndex {
    /// An empty index.
    pub fn new() -> Result<Self, McpError> {
        let connection = Connection::open_in_memory()
            .and_then(|c| {
                c.execute_batch(
                    "CREATE VIRTUAL TABLE tools USING fts5(\
                     name UNINDEXED, words, description, tokenize = 'unicode61')",
                )?;
                Ok(c)
            })
            .map_err(|e| McpError::Config(format!("cannot create the tool index: {e}")))?;
        Ok(Self {
            state: Mutex::new((connection, None)),
        })
    }

    /// Replaces the contents with `tools` unless they are already from
    /// `generation`.
    pub fn refresh(&self, generation: u64, tools: impl FnOnce() -> Vec<IndexedTool>) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if state.1 == Some(generation) {
            return;
        }
        let tools = tools();
        let result = (|| -> rusqlite::Result<()> {
            let transaction = state.0.transaction()?;
            transaction.execute("DELETE FROM tools", [])?;
            {
                let mut insert = transaction
                    .prepare("INSERT INTO tools (name, words, description) VALUES (?1, ?2, ?3)")?;
                for tool in &tools {
                    insert.execute(params![tool.name, words(&tool.name), tool.description])?;
                }
            }
            transaction.commit()
        })();
        match result {
            Ok(()) => state.1 = Some(generation),
            Err(error) => tracing::warn!(%error, "cannot rebuild the tool index"),
        }
    }

    /// Names of the best `limit` matches for `query`, best first.
    pub fn search(&self, query: &str, limit: usize) -> Vec<String> {
        let Some(expression) = match_expression(query) else {
            return Vec::new();
        };
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let found = (|| -> rusqlite::Result<Vec<String>> {
            let mut select = state.0.prepare(
                "SELECT name FROM tools WHERE tools MATCH ?1 \
                 ORDER BY bm25(tools, 0.0, 4.0, 1.0) LIMIT ?2",
            )?;
            let limit = i64::try_from(limit).unwrap_or(i64::MAX);
            let rows = select.query_map(params![expression, limit], |row| row.get(0))?;
            rows.collect()
        })();
        found.unwrap_or_else(|error| {
            tracing::warn!(%error, "tool search failed");
            Vec::new()
        })
    }
}

/// `mcp.files.read_file` as `mcp files read file`, so its parts match.
fn words(name: &str) -> String {
    name.replace(['.', '_', '-'], " ")
}

/// Prefix terms joined with OR, each quoted so FTS5 syntax in the query is
/// read as text.
fn match_expression(query: &str) -> Option<String> {
    let terms: Vec<String> = query
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .take(MAX_TERMS)
        .map(|word| format!("\"{}\"*", word.to_lowercase()))
        .collect();
    (!terms.is_empty()).then(|| terms.join(" OR "))
}

#[cfg(test)]
mod tests {
    use super::{IndexedTool, ToolIndex};

    fn tool(name: &str, description: &str) -> IndexedTool {
        IndexedTool {
            name: name.into(),
            description: description.into(),
        }
    }

    #[test]
    fn the_best_match_comes_first_and_syntax_is_text() {
        let index = ToolIndex::new().unwrap();
        index.refresh(1, || {
            vec![
                tool("mcp.fs.read_file", "Read a file from disk"),
                tool("mcp.fs.list_dir", "List a directory"),
                tool("mcp.web.fetch", "Fetch a web page and read its text"),
            ]
        });
        assert_eq!(index.search("read file", 2)[0], "mcp.fs.read_file");
        assert_eq!(index.search("directory", 5), vec!["mcp.fs.list_dir"]);
        assert!(index.search("\"NEAR( *:", 5).is_empty());
        assert!(index.search("  ", 5).is_empty());
    }
}
