//! Lean 4 tree-sitter grammar bindings.
//!
//! Bound through [`tree_sitter_language::LanguageFn`] rather than the
//! `tree-sitter` core crate, so the grammar is runtime-version-agnostic
//! and can coexist with any `tree-sitter` version in a dependency graph
//! (the core crate carries `links = "tree-sitter"`, which permits only
//! one copy per graph). Consumers convert into their own
//! `tree_sitter::Language` via `LANGUAGE.into()`.

use tree_sitter_language::LanguageFn;

extern "C" {
    fn tree_sitter_lean() -> *const ();
}

/// The tree-sitter [`LanguageFn`] for Lean 4.
///
/// Use with `parser.set_language(&tree_sitter_lean4::LANGUAGE.into())`.
pub const LANGUAGE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_lean) };

#[cfg(test)]
mod tests {
    #[test]
    fn test_can_load_grammar() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&super::LANGUAGE.into())
            .expect("Error loading lean language");
    }
}
