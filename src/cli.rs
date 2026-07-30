//! @file cli.rs
//!
//! Command-line surface: the `Cli` struct and `Commands` enum that
//! `clap` parses `argv` into. This is US-002's "CLI skeleton &
//! argument parsing" (Documentation/Sprints/Sprint1Planning.md).
//!
//! @layer       CLI
//! @depends     clap
//! @consumed-by main.rs
//!
//! @remarks
//! No separate stub/red/implement cycle here, unlike engine.rs. `clap`'s
//! derive macro generates the actual parsing logic from these
//! annotations at compile time — there's no hand-written behavior to
//! stub out and fill in later, so this struct definition is the
//! contract *and* the implementation in one step, the same way
//! `checks::CheckResult` and `checks::Context` were in US-001. The
//! tests below still matter (they pin down the exact parsed shape and
//! catch accidental breakage later), they just don't go through a
//! genuine red phase first.
//!
//! The `--json` flag is parsed here but not acted on yet — actual JSON
//! formatting is US-007 (Sprint 2). Sprint1Planning.md is explicit that
//! this story stops at wiring the flag structurally.

use clap::{Parser, Subcommand};

/// PortSide — network security checker.
#[derive(Debug, Parser)]
#[command(name = "portside", version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Run the configured set of network security checks.
    Check {
        /// Emit results as JSON instead of the human-readable default.
        ///
        /// Parsed only — not yet wired to any actual formatting.
        /// See US-007.
        #[arg(long)]
        json: bool,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_with_no_flags_parses_with_json_defaulting_to_false() {
        let cli = Cli::try_parse_from(["portside", "check"]).expect("should parse");

        let Commands::Check { json } = cli.command;
        assert!(!json);
    }

    #[test]
    fn check_json_flag_sets_json_true() {
        let cli = Cli::try_parse_from(["portside", "check", "--json"]).expect("should parse");

        let Commands::Check { json } = cli.command;
        assert!(json);
    }

    #[test]
    fn unknown_subcommand_fails_to_parse() {
        let result = Cli::try_parse_from(["portside", "not-a-real-subcommand"]);

        assert!(result.is_err());
    }

    #[test]
    fn missing_subcommand_fails_to_parse() {
        let result = Cli::try_parse_from(["portside"]);

        assert!(result.is_err());
    }
}
