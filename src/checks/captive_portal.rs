//! @file checks/captive_portal.rs
//!
//! Tier A check: requests a known "expect 204" endpoint and flags
//! anything other than a clean 204 as a sign of a captive portal
//! intercepting traffic (US-003, Documentation/Sprints/Sprint1Planning.md).
//!
//! @layer       Check implementation
//! @depends     checks::{Check, CheckResult, Context}, reqwest (blocking)
//! @consumed-by engine::run_checks, once wired into main.rs's check list
//!              (that wiring is a follow-up — US-003's own task
//!              breakdown scopes this story to the check module itself)
//!
//! @remarks
//! Implemented per US-003. Red was confirmed before this implementation
//! was written (2/2 new tests failed against the `todo!()` stub with
//! "not yet implemented" panics, 7/7 prior tests still green) — see
//! EngineeringStandards-Rust.md's TDD Workflow.
//!
//! Uses `reqwest::blocking` rather than async reqwest, to keep
//! `Check::run`'s synchronous signature from US-001 unchanged rather
//! than threading async/tokio through the whole engine for one HTTP
//! call — see the justification comment on the `reqwest` dependency in
//! Cargo.toml.
//!
//! Tests use `mockito`, not `wiremock` (EngineeringStandards-Rust.md's
//! general recommendation). Wiremock is async-only, and a blocking
//! reqwest call panics if it's invoked from inside an already-running
//! tokio runtime — which an async wiremock test necessarily is. mockito
//! exposes a synchronous API that matches this check's synchronous
//! design, so it's the correct tool here even though wiremock remains
//! the right default for anything built on async reqwest.
//!
//! Only the two acceptance-criteria cases are handled explicitly (clean
//! 204 vs. anything else received). A transport-level failure (DNS,
//! timeout, connection refused) reports Warn rather than Fail — "no
//! network" and "hostile network" aren't the same signal, and
//! collapsing them would make the check less useful, but this exact
//! mapping isn't in the story's GWT and is a judgment call, not a
//! literal requirement.

use std::time::Duration;

use crate::checks::{Check, CheckResult, Context};

/// Google's connectivity-check endpoint — the same "expect 204" URL
/// Android/Chrome OS use for this exact purpose.
const DEFAULT_ENDPOINT: &str = "http://connectivitycheck.gstatic.com/generate_204";

/// Request timeout for this check, kept well under the Tier A 5-second
/// budget (tripwire-project-plan.md §2) so one slow check can't consume
/// the whole run's budget by itself.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(4);

/// Detects a captive portal by requesting a known "expect 204" endpoint
/// and checking whether the response is a clean 204 or something else
/// (most commonly a redirect to a login page).
pub struct CaptivePortalCheck {
    endpoint: String,
}

impl CaptivePortalCheck {
    /// Builds a check against the default public "expect 204" endpoint.
    pub fn new() -> Self {
        Self::with_endpoint(DEFAULT_ENDPOINT)
    }

    /// Builds a check against an arbitrary endpoint — used by tests to
    /// point at a local mock server instead of the real internet.
    pub fn with_endpoint(endpoint: impl Into<String>) -> Self {
        Self {
            endpoint: endpoint.into(),
        }
    }
}

impl Default for CaptivePortalCheck {
    fn default() -> Self {
        Self::new()
    }
}

impl Check for CaptivePortalCheck {
    fn name(&self) -> &str {
        "captive_portal"
    }

    fn run(&self, _ctx: &Context) -> CheckResult {
        let client = match reqwest::blocking::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            // Redirects must NOT be auto-followed — a redirect response
            // is exactly the signal this check is looking for. Following
            // it would hide the thing we're trying to detect.
            .redirect(reqwest::redirect::Policy::none())
            .build()
        {
            Ok(client) => client,
            Err(_) => return CheckResult::Warn,
        };

        match client.get(&self.endpoint).send() {
            Ok(response) if response.status() == reqwest::StatusCode::NO_CONTENT => {
                CheckResult::Pass
            }
            Ok(_) => CheckResult::Fail,
            Err(_) => CheckResult::Warn,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_204_response_passes() {
        let mut server = mockito::Server::new();
        let _mock = server
            .mock("GET", "/generate_204")
            .with_status(204)
            .create();

        let check = CaptivePortalCheck::with_endpoint(format!("{}/generate_204", server.url()));

        let result = check.run(&Context);

        assert_eq!(result, CheckResult::Pass);
    }

    #[test]
    fn redirect_response_fails() {
        let mut server = mockito::Server::new();
        let _mock = server
            .mock("GET", "/generate_204")
            .with_status(302)
            .with_header("Location", "http://portal.example.com/login")
            .create();

        let check = CaptivePortalCheck::with_endpoint(format!("{}/generate_204", server.url()));

        let result = check.run(&Context);

        assert_eq!(result, CheckResult::Fail);
    }
}
