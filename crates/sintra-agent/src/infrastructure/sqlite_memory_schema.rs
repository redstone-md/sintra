//! Tables of the long-term memory in `sintra.db`.

/// The tables. `terms` holds the folded words of `text` (lowercase, `ё` as
/// `е`), which the FTS5 index covers, so prefix queries match inflected
/// forms the same way in both alphabets.
pub(super) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS memory_facts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    person TEXT NOT NULL,
    key TEXT,
    text TEXT NOT NULL,
    terms TEXT NOT NULL,
    source TEXT NOT NULL,
    pinned INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS memory_facts_person ON memory_facts(person);
CREATE VIRTUAL TABLE IF NOT EXISTS memory_facts_fts USING fts5(
    terms, content='memory_facts', content_rowid='id'
);
CREATE TRIGGER IF NOT EXISTS memory_facts_ai AFTER INSERT ON memory_facts BEGIN
    INSERT INTO memory_facts_fts(rowid, terms) VALUES (new.id, new.terms);
END;
CREATE TRIGGER IF NOT EXISTS memory_facts_ad AFTER DELETE ON memory_facts BEGIN
    INSERT INTO memory_facts_fts(memory_facts_fts, rowid, terms)
    VALUES ('delete', old.id, old.terms);
END;
CREATE TRIGGER IF NOT EXISTS memory_facts_au AFTER UPDATE ON memory_facts BEGIN
    INSERT INTO memory_facts_fts(memory_facts_fts, rowid, terms)
    VALUES ('delete', old.id, old.terms);
    INSERT INTO memory_facts_fts(rowid, terms) VALUES (new.id, new.terms);
END;
CREATE TABLE IF NOT EXISTS memory_profiles (
    person TEXT PRIMARY KEY,
    profile TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);
";
