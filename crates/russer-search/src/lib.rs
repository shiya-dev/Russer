//! RUSSER's local full-text search index. Search and ranking run locally in SQLite FTS5.
use rusqlite::{params, Connection};
use std::path::Path;

#[derive(Clone, Debug, PartialEq)]
pub struct SearchResult { pub title: String, pub url: String, pub snippet: String, pub score: f64 }
pub struct SearchIndex { db: Connection }

impl SearchIndex {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, String> {
        let db = Connection::open(path).map_err(|e| e.to_string())?;
        db.execute_batch("PRAGMA journal_mode=WAL; CREATE VIRTUAL TABLE IF NOT EXISTS pages USING fts5(title, url UNINDEXED, body, tokenize='unicode61 remove_diacritics 2');")
            .map_err(|e| format!("Could not initialize RUSSER Search index: {e}"))?;
        Ok(Self { db })
    }
    pub fn index_page(&mut self, title: &str, url: &str, body: &str) -> Result<(), String> {
        if title.trim().is_empty() || url.trim().is_empty() || body.trim().is_empty() { return Err("A page needs a title, URL, and searchable text.".into()); }
        if !(url.starts_with("https://") || url.starts_with("http://")) { return Err("Only HTTP and HTTPS pages can be indexed.".into()); }
        self.db.execute("DELETE FROM pages WHERE url = ?1", [url]).map_err(|e| e.to_string())?;
        self.db.execute("INSERT INTO pages(title, url, body) VALUES (?1, ?2, ?3)", params![title, url, body]).map_err(|e| e.to_string())?;
        Ok(())
    }
    pub fn search(&self, input: &str, limit: usize) -> Result<Vec<SearchResult>, String> {
        let query = input.split_whitespace().map(|word| {
            let safe: String = word.chars().filter(|c| c.is_alphanumeric()).collect();
            if safe.is_empty() { String::new() } else { format!("\\\"{safe}\\\"") }
        }).filter(|word| !word.is_empty()).collect::<Vec<_>>().join(" OR ");
        if query.is_empty() { return Ok(Vec::new()); }
        let mut statement = self.db.prepare("SELECT title, url, snippet(pages, 2, '<b>', '</b>', ' … ', 18), bm25(pages, 5.0, 0.0, 1.0) FROM pages WHERE pages MATCH ?1 ORDER BY bm25(pages, 5.0, 0.0, 1.0) LIMIT ?2").map_err(|e| e.to_string())?;
        let rows = statement.query_map(params![query, limit.clamp(1, 50) as i64], |row| Ok(SearchResult { title: row.get(0)?, url: row.get(1)?, snippet: row.get(2)?, score: row.get(3)? })).map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }
    pub fn page_count(&self) -> Result<u64, String> {
        self.db.query_row("SELECT count(*) FROM pages", [], |row| row.get(0)).map_err(|e| e.to_string())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn indexes_and_searches_locally() {
        let mut index = SearchIndex::open(":memory:").unwrap();
        index.index_page("Rust language", "https://www.rust-lang.org/", "Rust empowers everyone to build reliable software.").unwrap();
        index.index_page("SQLite", "https://sqlite.org/", "A small embedded relational database.").unwrap();
        let results = index.search("reliable software", 10).unwrap();
        assert_eq!(results.len(), 1); assert_eq!(results[0].url, "https://www.rust-lang.org/"); assert_eq!(index.page_count().unwrap(), 2);
    }
    #[test] fn rejects_unsafe_urls_and_empty_documents() {
        let mut index = SearchIndex::open(":memory:").unwrap();
        assert!(index.index_page("bad", "file:///etc/passwd", "text").is_err());
        assert!(index.index_page("", "https://example.com", "text").is_err());
    }
}
