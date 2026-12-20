//! Simple persistent bookmark storage (`~/Gophie/bookmarks.tsv`).

use std::fs;
use std::path::PathBuf;

use crate::net::GopherItemType;

/// A single saved Gopher bookmark.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bookmark {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub item_type: GopherItemType,
}

/// Flat bookmark store backed by a TSV file on disk.
#[derive(Debug)]
pub struct BookmarkStore {
    items: Vec<Bookmark>,
    next_id: u64,
    path: Option<PathBuf>,
}

impl Default for BookmarkStore {
    fn default() -> Self {
        Self::new()
    }
}

impl BookmarkStore {
    /// Creates an empty in-memory bookmark store.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            next_id: 1,
            path: None,
        }
    }

    /// Loads bookmarks from `path` (or starts empty if the file does not exist yet).
    pub fn load(path: PathBuf) -> Self {
        let mut store = Self {
            items: Vec::new(),
            next_id: 1,
            path: Some(path),
        };
        store.reload();
        store
    }

    /// Returns all saved bookmarks in insertion order.
    pub fn items(&self) -> &[Bookmark] {
        &self.items
    }

    /// Returns `true` if a bookmark for `url` already exists (case-insensitive).
    pub fn contains_url(&self, url: &str) -> bool {
        let needle = normalize_url(url);
        self.items
            .iter()
            .any(|b| normalize_url(&b.url) == needle)
    }

    /// Adds a bookmark if its URL is not already present and persists to disk.
    /// Returns `true` if added, `false` if it was a duplicate or empty.
    pub fn add(&mut self, title: String, url: String, item_type: GopherItemType) -> bool {
        let url = url.trim().to_string();
        if url.is_empty() || self.contains_url(&url) {
            return false;
        }
        let clean_title = title.trim();
        let final_title = if clean_title.is_empty() {
            url.clone()
        } else {
            clean_title.to_string()
        };

        let id = self.next_id;
        self.next_id += 1;
        self.items.push(Bookmark {
            id,
            title: final_title,
            url,
            item_type,
        });
        self.save();
        true
    }

    /// Removes the bookmark with `id` and persists to disk.
    pub fn remove(&mut self, id: u64) {
        let prev_len = self.items.len();
        self.items.retain(|b| b.id != id);
        if self.items.len() != prev_len {
            self.save();
        }
    }

    fn reload(&mut self) {
        let Some(path) = &self.path else {
            return;
        };
        let Ok(content) = fs::read_to_string(path) else {
            return;
        };

        for line in content.lines() {
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() < 3 {
                continue;
            }
            let type_code = cols[0].chars().next().unwrap_or('1');
            let title = cols[1].trim();
            let url = cols[2].trim();
            if url.is_empty() {
                continue;
            }

            let id = self.next_id;
            self.next_id += 1;
            self.items.push(Bookmark {
                id,
                title: if title.is_empty() {
                    url.to_string()
                } else {
                    title.to_string()
                },
                url: url.to_string(),
                item_type: GopherItemType::from_code(type_code),
            });
        }
    }

    fn save(&self) {
        let Some(path) = &self.path else {
            return;
        };
        let clean = |s: &str| s.replace(['\t', '\r', '\n'], " ");
        let mut out = String::new();
        for b in &self.items {
            out.push_str(&format!(
                "{}\t{}\t{}\n",
                b.item_type.code(),
                clean(&b.title),
                clean(&b.url)
            ));
        }
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Err(err) = fs::write(path, out) {
            eprintln!("Failed to save bookmarks: {}", err);
        }
    }
}

fn normalize_url(url: &str) -> String {
    url.trim()
        .trim_end_matches('/')
        .to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persists_deduplicates_and_removes_bookmarks() {
        let tmp = std::env::temp_dir().join("gophie_test_bookmarks.tsv");
        let _ = fs::remove_file(&tmp);

        let mut store = BookmarkStore::load(tmp.clone());
        assert!(store.add(
            "Floodgap".into(),
            "gopher.floodgap.com".into(),
            GopherItemType::GopherMenu
        ));
        // Duplicate URL should be ignored.
        assert!(!store.add(
            "Floodgap Again".into(),
            "gopher.floodgap.com/".into(),
            GopherItemType::GopherMenu
        ));
        assert!(store.add(
            "SDF".into(),
            "sdf.org".into(),
            GopherItemType::GopherMenu
        ));

        let mut reloaded = BookmarkStore::load(tmp.clone());
        assert_eq!(reloaded.items().len(), 2);
        assert_eq!(reloaded.items()[0].title, "Floodgap");
        assert_eq!(reloaded.items()[1].url, "sdf.org");

        let first_id = reloaded.items()[0].id;
        reloaded.remove(first_id);
        let after_remove = BookmarkStore::load(tmp.clone());
        assert_eq!(after_remove.items().len(), 1);
        assert_eq!(after_remove.items()[0].url, "sdf.org");

        let _ = fs::remove_file(&tmp);
    }
}
