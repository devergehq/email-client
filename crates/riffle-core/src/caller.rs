//! The `Caller` capability (15 D5, decisions D32, D119).
//!
//! Every core action that can change mail takes a [`Caller`]. The actions
//! in [`HumanOnlyAction`] — send, forward, delete, edit filters, edit
//! settings — take a [`HumanCaller`] by reference instead.
//!
//! **How `HumanCaller` is restricted (decisions D119).** It has no public
//! constructor and is neither `Clone` nor `Copy`. [`HumanCaller::claim`]
//! returns `Some` exactly once per process; riffle-app claims it at startup
//! before any other code runs, so any later claim, from any crate, gets
//! `None`. The compile-time guarantee is the crate graph: no crate reachable
//! from riffle-mcp or riffle-agent may depend on riffle-send (REQ-PLT-24),
//! so an agent cannot reach a send implementation whatever it holds.

use std::sync::atomic::{AtomicBool, Ordering};

static CLAIMED: AtomicBool = AtomicBool::new(false);

/// Proof that the caller is the human-facing UI. See the module docs.
#[derive(Debug)]
pub struct HumanCaller {
    _private: (),
}

impl HumanCaller {
    /// Returns `Some` the first time it is called in this process and
    /// `None` on every later call.
    pub fn claim() -> Option<HumanCaller> {
        if CLAIMED.swap(true, Ordering::SeqCst) {
            None
        } else {
            Some(HumanCaller { _private: () })
        }
    }

    /// A `HumanCaller` for tests in other crates, which cannot all race to
    /// `claim()`. Only with the `test-support` feature, which may be enabled
    /// only under `[dev-dependencies]`.
    #[cfg(feature = "test-support")]
    pub fn for_tests() -> HumanCaller {
        HumanCaller { _private: () }
    }

    #[cfg(test)]
    pub(crate) fn test_only() -> HumanCaller {
        HumanCaller { _private: () }
    }
}

/// An MCP agent client (08), identified by its configured client name.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AgentCaller {
    pub client: String,
}

/// Who is asking a core action to run.
#[derive(Debug)]
pub enum Caller<'a> {
    /// The UI, holding the process's one `HumanCaller`.
    Human(&'a HumanCaller),
    /// An MCP client or the built-in inbox agent.
    Agent(AgentCaller),
    /// Riffle itself: sync, snooze wake-up, rules.
    System,
}

impl Caller<'_> {
    pub fn is_human(&self) -> bool {
        matches!(self, Caller::Human(_))
    }

    /// The `HumanCaller`, if this caller is the human UI.
    pub fn human(&self) -> Option<&HumanCaller> {
        match self {
            Caller::Human(h) => Some(h),
            _ => None,
        }
    }
}

/// Actions that need a `HumanCaller` (15 D5, REQ-SEC-20).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HumanOnlyAction {
    Send,
    Forward,
    Delete,
    EditFilters,
    EditSettings,
}

/// Error when a human-only action is attempted without a `HumanCaller`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NotHuman(pub HumanOnlyAction);

impl std::fmt::Display for NotHuman {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?} can only be done by a person in Riffle", self.0)
    }
}
impl std::error::Error for NotHuman {}

/// Gate for code paths that receive a general [`Caller`] and must refuse
/// human-only actions from anyone else.
pub fn require_human<'a>(caller: &'a Caller<'a>, action: HumanOnlyAction) -> Result<&'a HumanCaller, NotHuman> {
    caller.human().ok_or(NotHuman(action))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// REQ-SEC-20 / REQ-AGT-10 (decisions D119): `claim()` hands out the
    /// process's one HumanCaller, and every later claim gets `None`.
    #[test]
    fn sec_20_agt_10_claim_returns_some_exactly_once() {
        let first = HumanCaller::claim();
        let second = HumanCaller::claim();
        let third = HumanCaller::claim();
        assert!(first.is_some());
        assert!(second.is_none());
        assert!(third.is_none());
        // Concurrent claims after the first also fail.
        let handles: Vec<_> = (0..8).map(|_| std::thread::spawn(|| HumanCaller::claim().is_none())).collect();
        assert!(handles.into_iter().all(|h| h.join().unwrap()));
    }

    #[test]
    fn sec_20_agent_and_system_callers_refused_human_only_actions() {
        let agent = Caller::Agent(AgentCaller { client: "bob".into() });
        assert_eq!(require_human(&agent, HumanOnlyAction::Send).unwrap_err(), NotHuman(HumanOnlyAction::Send));
        assert!(require_human(&Caller::System, HumanOnlyAction::Delete).is_err());
        let h = HumanCaller::test_only();
        let human = Caller::Human(&h);
        assert!(require_human(&human, HumanOnlyAction::EditSettings).is_ok());
    }
}
