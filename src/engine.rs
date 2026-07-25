//! @file engine.rs
//!
//! The check-engine dispatch loop: runs every configured `Check`
//! against a shared `Context` and collects the results. This is the
//! "engine loop" item in US-001's task breakdown
//! (Documentation/Sprints/Sprint1Planning.md).
//!
//! @layer       Core engine
//! @depends     checks::{Check, CheckResult, Context}
//! @consumed-by main.rs (US-002, once CLI wiring exists)
//!
//! @remarks
//! Implemented per US-001. Red was confirmed on 2026-07-23 (all three
//! tests below failed against the `todo!()` stub with "not yet
//! implemented" panics at the expected call site) before this
//! implementation was written — see EngineeringStandards-Rust.md's TDD
//! Workflow.
//!
//! Per this repo's Testing Rules ("test file mirrors source file
//! location"), tests live in an inline `#[cfg(test)] mod tests` block
//! rather than a separate file — the standard Rust convention, and the
//! most literal reading of "next to the source" for a single-crate Rust
//! project.

use crate::checks::{Check, CheckResult, Context};

/// A single check's result, paired with the check's name for reporting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckOutcome {
    pub name: String,
    pub result: CheckResult,
}

/// Runs every check in `checks` against `ctx`, in order, and collects
/// each one's outcome.
///
/// Each check runs independently: one check's result never affects
/// whether or how the next check runs, and a check that reports
/// [`CheckResult::SkippedInsufficientPrivilege`] is collected cleanly
/// rather than causing a panic (US-001 acceptance criteria).
pub fn run_checks(checks: &[Box<dyn Check>], ctx: &Context) -> Vec<CheckOutcome> {
    checks
        .iter()
        .map(|check| CheckOutcome {
            name: check.name().to_string(),
            result: check.run(ctx),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Always reports Pass — confirms basic dispatch + collection.
    struct AlwaysPass;
    impl Check for AlwaysPass {
        fn name(&self) -> &str {
            "always_pass"
        }
        fn run(&self, _ctx: &Context) -> CheckResult {
            CheckResult::Pass
        }
    }

    /// Always reports SkippedInsufficientPrivilege — confirms that
    /// variant is collected cleanly, with no panic.
    struct AlwaysSkipped;
    impl Check for AlwaysSkipped {
        fn name(&self) -> &str {
            "always_skipped"
        }
        fn run(&self, _ctx: &Context) -> CheckResult {
            CheckResult::SkippedInsufficientPrivilege
        }
    }

    #[test]
    fn dispatches_a_single_check_and_collects_its_result() {
        let checks: Vec<Box<dyn Check>> = vec![Box::new(AlwaysPass)];

        let outcomes = run_checks(&checks, &Context);

        assert_eq!(outcomes.len(), 1);
        assert_eq!(outcomes[0].name, "always_pass");
        assert_eq!(outcomes[0].result, CheckResult::Pass);
    }

    #[test]
    fn runs_multiple_checks_independently_and_preserves_order() {
        let checks: Vec<Box<dyn Check>> = vec![Box::new(AlwaysSkipped), Box::new(AlwaysPass)];

        let outcomes = run_checks(&checks, &Context);

        assert_eq!(outcomes.len(), 2);
        assert_eq!(outcomes[0].name, "always_skipped");
        assert_eq!(
            outcomes[0].result,
            CheckResult::SkippedInsufficientPrivilege
        );
        assert_eq!(outcomes[1].name, "always_pass");
        assert_eq!(outcomes[1].result, CheckResult::Pass);
    }

    #[test]
    fn insufficient_privilege_result_is_collected_cleanly_without_panicking() {
        let checks: Vec<Box<dyn Check>> = vec![Box::new(AlwaysSkipped)];

        let outcomes = run_checks(&checks, &Context);

        assert_eq!(outcomes.len(), 1);
        assert_eq!(
            outcomes[0].result,
            CheckResult::SkippedInsufficientPrivilege
        );
    }
}
