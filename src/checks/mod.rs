//! @file checks/mod.rs
//!
//! Defines the shared contract every security check implements: the
//! `Check` trait, its `CheckResult` outcome type, and the `Context` it
//! runs against. This is the core of US-001 (Documentation/Backlog.md) —
//! individual checks (captive_portal.rs in US-003, dns_sanity.rs and
//! tls_pin.rs in Sprint 2, arp_spoof.rs and vpn_killswitch.rs in Sprint 3)
//! each implement `Check` in their own module, per
//! Documentation/tripwire-project-plan.md §3.
//!
//! @layer       Core domain contract
//! @depends     None
//! @consumed-by engine::run_checks; individual check modules (US-003+)
//!
//! @remarks
//! `Context` is deliberately a near-empty marker type for now. Per the
//! US-001 task breakdown ("keep minimal for now; expand only when a
//! later check actually needs a new field, not speculatively") and
//! Engineering Standards Rule 2 (simplicity is the default), fields are
//! added here only when a concrete check needs them — e.g. elevated-
//! privilege data for Tier B checks lands with US-011/US-012, not now.

/// Contract every security check implements.
///
/// A `Check` is a single, independently runnable unit: given a
/// [`Context`], it reports a [`CheckResult`] without depending on any
/// other check having run first or on run order
/// (Sprint1Planning.md US-001 acceptance criteria).
pub trait Check {
    /// Short, stable identifier for this check (e.g. `"captive_portal"`),
    /// used by the engine to attribute results for reporting.
    ///
    /// This method isn't in the literal US-001 task text, but every
    /// consumer of `run_checks` (the Sprint Review self-demo, later
    /// human/JSON reporting in US-006/US-007) needs to know which
    /// check produced which result — so it's added here as a minimal,
    /// justified extension of the stated contract rather than deferred
    /// and reworked later.
    fn name(&self) -> &str;

    /// Runs this check against `ctx` and returns its outcome.
    ///
    /// Implementations must not panic. A check that cannot run because
    /// it requires elevated privileges the current process doesn't
    /// have reports [`CheckResult::SkippedInsufficientPrivilege`]
    /// rather than panicking.
    fn run(&self, ctx: &Context) -> CheckResult;
}

/// Outcome of running a single [`Check`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckResult {
    /// The check ran and found nothing wrong.
    Pass,
    /// The check ran and found a problem.
    Fail,
    /// The check ran and found something worth flagging, short of a
    /// hard failure.
    Warn,
    /// The check could not run because it requires elevated
    /// privileges (root/sudo) the current process does not have.
    SkippedInsufficientPrivilege,
}

/// Shared state passed to every check at run time.
///
/// Intentionally empty for Sprint 1 — US-001/US-002/US-003 don't need
/// any shared state yet. See `@remarks` above.
#[derive(Debug, Default)]
pub struct Context;

pub mod captive_portal;
