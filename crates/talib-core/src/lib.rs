//! Core of talib: the behaviour of the encyclopedia, shared by the app and the command line.

pub mod books;
pub mod catalog;
pub mod content;
pub mod counterparts;
pub mod criticism;
pub mod critics;
pub mod data;
pub mod digest;
pub mod expressions;
pub mod filter;
pub mod isnad;
pub mod judgments;
pub mod lists;
pub mod markup;
pub mod markup_index;
pub mod matn_comparison;
pub mod mentions;
pub mod morph;
pub mod named_topics;
pub mod narrators;
pub mod nested;
pub mod nodes;
pub mod not_names;
pub mod packed;
pub mod relations;
pub mod sahih_words;
pub mod schema;
pub mod search;
pub mod services;
pub mod soundness;
pub mod takhreej;
pub mod taqrib;
pub mod text;
pub mod tree_search;
pub mod trees;
pub mod unnamed_critics;
pub mod userdb;

/// The crate version, for the CLI and the About screen.
#[must_use]
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_major_minor_patch() {
        // the About screen and `talib-cli` show it as is: three numbers
        let parts: Vec<&str> = version().split('.').collect();
        assert_eq!(parts.len(), 3, "{}", version());
        assert!(
            parts.iter().all(|p| p.parse::<u32>().is_ok()),
            "{}",
            version()
        );
    }
}
