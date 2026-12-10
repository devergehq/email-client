//! Spell checking for Edit › Spelling (REQ-MNU-20), through riffle-platform's
//! trait: `NSSpellChecker` on macOS, `ISpellChecker` on Windows. The app
//! installs [`riffle_platform::spelling::PlatformSpellCheck`] at launch;
//! until then (and in tests) the word list answers.

pub use riffle_platform::spelling::*;

use std::cell::RefCell;
use std::sync::Arc;

thread_local! {
    static CHECKER: RefCell<Option<Arc<dyn SpellCheck>>> = const { RefCell::new(None) };
}

/// Use `checker` for compose's underlines and the Spelling menu.
pub fn install(checker: Arc<dyn SpellCheck>) {
    CHECKER.with(|c| *c.borrow_mut() = Some(checker));
}

/// The checker in use: the installed one, else the word list.
pub fn current() -> Arc<dyn SpellCheck> {
    CHECKER.with(|c| c.borrow().clone()).unwrap_or_else(|| Arc::new(WordList::default()))
}
