//! Basic search — lexical (title/body) plus type/domain/tag filtering over the
//! cache (PRD §7 "Basic search"). This is *not* the four-layer fusion search
//! (lexical + semantic + structural + temporal, RRF-ranked) — that's Phase 4.
//! Matches the resolved display title, path, and body (ADR-042).

use crate::cache::{Cache, CachedNode};
use crate::error::IrisResult;
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct SearchFilters<'a> {
    pub node_type: Option<&'a str>,
    pub domain: Option<&'a str>,
    pub tag: Option<&'a str>,
}

/// Search by `query` (matched against title, path and body, case-insensitive substring),
/// narrowed by `filters`. An empty `query` returns everything matching the filters.
/// Excludes soft-deleted and template nodes (DECISION_LOG.md ADR-026 Tier 1:
/// templates are excluded from normal views/search).
pub fn search(cache: &Cache, query: &str, filters: &SearchFilters) -> IrisResult<Vec<CachedNode>> {
    let mut results = cache.query_nodes(
        "SELECT * FROM nodes WHERE deleted_at IS NULL AND is_template = 0
           AND (?1 = '' OR path LIKE '%' || ?1 || '%' COLLATE NOCASE
                         OR title LIKE '%' || ?1 || '%' COLLATE NOCASE
                         OR body LIKE '%' || ?1 || '%' COLLATE NOCASE)
           AND (?2 IS NULL OR node_type = ?2)
           AND (?3 IS NULL OR domain = ?3)
           AND (?4 IS NULL OR (',' || tags || ',') LIKE '%,' || ?4 || ',%')
         ORDER BY id",
        rusqlite::params![query, filters.node_type, filters.domain, filters.tag],
    )?;
    if !query.is_empty() {
        let query = query.to_ascii_lowercase();
        // Stable sorting retains the SQL id order for equal scores and all node types.
        results.sort_by_key(|node| match_rank(node, &query));
    }
    Ok(results)
}

fn match_rank(node: &CachedNode, query: &str) -> u8 {
    let title = node.title.to_ascii_lowercase();
    let filename = Path::new(&node.path)
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    if title == query || filename == query {
        0
    } else if title.starts_with(query) || filename.starts_with(query) {
        1
    } else if title.contains(query) || filename.contains(query) {
        2
    } else if node.path.to_ascii_lowercase().contains(query) {
        3
    } else {
        4
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vault::Vault;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = std::env::temp_dir().join(format!("iris-search-test-{label}-{nanos}"));
            fs::create_dir_all(&path).unwrap();
            TempDir(path)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn note(id: &str, domain: &str, tags: &str, body: &str) -> String {
        format!(
            "\
---
id: {id}
type: note
created: 2026-01-15T09:30:00Z
modified: 2026-01-15T09:30:00Z
schema_version: 1
domain: {domain}
tags: [{tags}]
---

{body}
"
        )
    }

    fn setup(dir: &Path) -> Cache {
        let vault = Vault::create(dir).unwrap();
        vault
            .write_node(
                "notes/trading.md",
                &note(
                    "01JQZ8TRADING000000000000A",
                    "trading",
                    "fear, greed",
                    "Markets overreact to fear.",
                ),
            )
            .unwrap();
        vault
            .write_node(
                "notes/music.md",
                &note(
                    "01JQZ8MUSIC00000000000000B",
                    "music",
                    "riff",
                    "A new riff idea in D minor.",
                ),
            )
            .unwrap();
        let mut cache = Cache::open_in_memory().unwrap();
        cache.rebuild(&vault).unwrap();
        cache
    }

    #[test]
    fn search_excludes_template_nodes() {
        let dir = TempDir::new("template-exclude");
        let vault = Vault::create(dir.path()).unwrap();
        vault
            .write_node(
                "templates/daily.md",
                "\
---
id: 01JQZ8TEMPLATE00000000000A
type: note
created: 2026-01-15T09:30:00Z
modified: 2026-01-15T09:30:00Z
schema_version: 1
is_template: true
---

A template note.
",
            )
            .unwrap();
        let mut cache = Cache::open_in_memory().unwrap();
        cache.rebuild(&vault).unwrap();

        let results = search(&cache, "", &SearchFilters::default()).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn empty_query_returns_everything() {
        let dir = TempDir::new("empty-query");
        let cache = setup(dir.path());
        let results = search(&cache, "", &SearchFilters::default()).unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn ranks_match_strength_before_id_or_node_type() {
        let dir = TempDir::new("ranking");
        let vault = Vault::create(dir.path()).unwrap();
        for (index, path, title, body, kind) in [
            (0, "notes/body.md", "Other", "README in body", "project"),
            (1, "readme/path.md", "Other", "", "note"),
            (2, "notes/substring.md", "My README guide", "", "note"),
            (3, "notes/prefix.md", "README guide", "", "note"),
            (4, "notes/exact.md", "README", "", "task"),
            (5, "notes/README.md", "Different heading", "", "note"),
        ] {
            let source = note(&format!("rank-{index}"), "test", "", body).replacen(
                "type: note",
                &format!("type: {kind}\ntitle: {title}"),
                1,
            );
            vault.write_node(path, &source).unwrap();
        }
        let mut cache = Cache::open_in_memory().unwrap();
        cache.rebuild(&vault).unwrap();
        let paths = |query| {
            search(&cache, query, &SearchFilters::default())
                .unwrap()
                .into_iter()
                .map(|node| node.path)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            paths("rEaDmE"),
            [
                "notes/exact.md",
                "notes/README.md",
                "notes/prefix.md",
                "notes/substring.md",
                "readme/path.md",
                "notes/body.md"
            ]
        );
        assert_eq!(paths("")[0], "notes/body.md");
        let filtered = search(
            &cache,
            "readme",
            &SearchFilters {
                node_type: Some("task"),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].path, "notes/exact.md");
    }

    #[test]
    fn body_match_is_case_insensitive() {
        let dir = TempDir::new("body-match");
        let cache = setup(dir.path());
        let results = search(&cache, "FEAR", &SearchFilters::default()).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "01JQZ8TRADING000000000000A");
    }

    #[test]
    fn path_match_works_too() {
        let dir = TempDir::new("path-match");
        let cache = setup(dir.path());
        let results = search(&cache, "music", &SearchFilters::default()).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "01JQZ8MUSIC00000000000000B");
    }

    #[test]
    fn domain_filter_narrows_results() {
        let dir = TempDir::new("domain-filter");
        let cache = setup(dir.path());
        let filters = SearchFilters {
            domain: Some("music"),
            ..Default::default()
        };
        let results = search(&cache, "", &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "01JQZ8MUSIC00000000000000B");
    }

    #[test]
    fn tag_filter_matches_whole_tag_only() {
        let dir = TempDir::new("tag-filter");
        let cache = setup(dir.path());

        let matches_fear = search(
            &cache,
            "",
            &SearchFilters {
                tag: Some("fear"),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(matches_fear.len(), 1);

        // "fea" must not match "fear" as a substring — whole-tag matching only.
        let matches_partial = search(
            &cache,
            "",
            &SearchFilters {
                tag: Some("fea"),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(matches_partial.is_empty());
    }
}
