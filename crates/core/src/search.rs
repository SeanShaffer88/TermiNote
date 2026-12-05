//! Structured note search shared by the GUI list filter and the CLI.
//!
//! Queries support AND-combined terms:
//! - bare text matches title, tags, and body
//! - `tag:work` matches one tag (substring, case-insensitive)
//! - `title:meeting` matches the title only
//! - `is:pinned` matches pinned notes
//! - `"exact phrase"` matches a literal body/title substring

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QueryTerm {
    Text(String),
    Phrase(String),
    Tag(String),
    Title(String),
    Pinned,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Query {
    pub terms: Vec<QueryTerm>,
}

impl Query {
    pub fn is_empty(&self) -> bool {
        self.terms.is_empty()
    }
}

/// Parse a raw query string into structured terms.
pub fn parse_query(input: &str) -> Query {
    let mut terms = Vec::new();
    let mut chars = input.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if ch.is_whitespace() {
            continue;
        }
        let rest = &input[index..];
        if rest.starts_with('"') {
            if let Some(length) = rest[1..].find('"') {
                let phrase = rest[1..1 + length].trim().to_string();
                for _ in 0..length + 1 {
                    chars.next();
                }
                if !phrase.is_empty() {
                    terms.push(QueryTerm::Phrase(phrase));
                }
                continue;
            }
        }
        let end = rest
            .find(char::is_whitespace)
            .unwrap_or(rest.len());
        let token = &rest[..end];
        for _ in 1..token.chars().count() {
            chars.next();
        }
        if let Some(value) = token.strip_prefix("tag:") {
            let value = value.trim().to_lowercase();
            if !value.is_empty() {
                terms.push(QueryTerm::Tag(value));
            }
        } else if let Some(value) = token.strip_prefix("title:") {
            let value = value.trim().to_lowercase();
            if !value.is_empty() {
                terms.push(QueryTerm::Title(value));
            }
        } else if token.eq_ignore_ascii_case("is:pinned") {
            terms.push(QueryTerm::Pinned);
        } else if token.eq_ignore_ascii_case("is:tagged") {
            terms.push(QueryTerm::Tag(String::new()));
        } else {
            let text = token.trim().to_lowercase();
            if !text.is_empty() {
                terms.push(QueryTerm::Text(text));
            }
        }
    }
    Query { terms }
}

impl QueryTerm {
    fn matches(&self, note: &crate::Note) -> bool {
        match self {
            QueryTerm::Text(text) => {
                note.title.to_lowercase().contains(text)
                    || note.body.to_lowercase().contains(text)
                    || note
                        .tags
                        .iter()
                        .any(|tag| tag.to_lowercase().contains(text))
            }
            QueryTerm::Phrase(phrase) => {
                let phrase = phrase.to_lowercase();
                note.title.to_lowercase().contains(&phrase)
                    || note.body.to_lowercase().contains(&phrase)
            }
            QueryTerm::Tag(tag) => {
                if tag.is_empty() {
                    !note.tags.is_empty()
                } else {
                    note.tags
                        .iter()
                        .any(|value| value.to_lowercase().contains(tag))
                }
            }
            QueryTerm::Title(title) => note.title.to_lowercase().contains(title),
            QueryTerm::Pinned => note.pinned,
        }
    }
}

/// All terms must match.
pub fn matches_query(note: &crate::Note, query: &Query) -> bool {
    query.terms.iter().all(|term| term.matches(note))
}

/// Higher is better. Title hits rank above tag hits, which rank above body
/// hits; pinned notes get a small boost.
pub fn relevance(note: &crate::Note, query: &Query) -> u32 {
    let mut score = 0;
    if note.pinned {
        score += 1;
    }
    for term in &query.terms {
        let text = match term {
            QueryTerm::Text(text) | QueryTerm::Phrase(text) | QueryTerm::Title(text) => {
                text.to_lowercase()
            }
            QueryTerm::Tag(tag) if !tag.is_empty() => tag.to_lowercase(),
            QueryTerm::Tag(_) | QueryTerm::Pinned => continue,
        };
        let title = note.title.to_lowercase();
        if title.contains(&text) {
            score += 8;
            if title.starts_with(&text) {
                score += 2;
            }
        }
        if note
            .tags
            .iter()
            .any(|tag| tag.to_lowercase().contains(&text))
        {
            score += 4;
        }
        if note.body.to_lowercase().contains(&text) {
            score += 2;
        }
    }
    score
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(title: &str, body: &str, tags: &[&str]) -> crate::Note {
        crate::Note {
            title: title.into(),
            body: body.into(),
            tags: tags.iter().map(|tag| (*tag).to_string()).collect(),
            pinned: false,
            ..Default::default()
        }
    }

    #[test]
    fn bare_terms_match_title_tags_and_body() {
        let query = parse_query("work rust");
        let sample = note("Rust tips", "ship it", &["work"]);
        assert!(matches_query(&sample, &query));
        assert!(!matches_query(&note("Go tips", "ship it", &["home"]), &query));
    }

    #[test]
    fn operators_narrow_the_match() {
        let sample = note("Meeting notes", "budget talk", &["work", "finance"]);
        assert!(matches_query(&sample, &parse_query("tag:finance")));
        assert!(matches_query(&sample, &parse_query("title:meeting")));
        assert!(!matches_query(&sample, &parse_query("title:budget")));
        assert!(!matches_query(&sample, &parse_query("is:pinned")));
        assert!(matches_query(&sample, &parse_query("is:tagged")));
        assert!(matches_query(
            &note("X", "exact phrase here", &[]),
            &parse_query("\"exact phrase\"")
        ));
        assert!(!matches_query(
            &note("X", "phrase exact here", &[]),
            &parse_query("\"exact phrase\"")
        ));
    }

    #[test]
    fn empty_query_matches_everything() {
        let query = parse_query("   ");
        assert!(query.is_empty());
        assert!(matches_query(&note("a", "b", &[]), &query));
    }

    #[test]
    fn relevance_ranks_title_above_body_and_boosts_pinned() {
        let query = parse_query("rust");
        let body_only = note("Ideas", "learn rust", &[]);
        let title_hit = note("Rust ideas", "nothing", &[]);
        let pinned = crate::Note {
            pinned: true,
            ..note("Rust ideas", "nothing", &[])
        };
        assert!(relevance(&title_hit, &query) > relevance(&body_only, &query));
        assert!(relevance(&pinned, &query) > relevance(&title_hit, &query));
    }
}
