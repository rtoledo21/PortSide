//! @file main.rs
//!
//! Binary entry point. Parses argv via `cli::Cli`, dispatches on the
//! resulting subcommand, and runs the configured checks through the
//! US-001 engine.
//!
//! @depends     portside::cli, portside::engine, portside::checks,
//!              portside::checks::captive_portal
//! @consumed-by Nothing — invoked directly as the binary
//!
//! @remarks
//! Exit-code handling is intentionally minimal: `Cli::parse()` already
//! exits non-zero on invalid arguments (clap's own default behavior —
//! not reimplemented here), and a successful parse always falls through
//! to a normal `main` return (exit 0), regardless of what individual
//! checks report. That's the acceptance criteria for US-002 ("exits
//! non-zero only on invalid arguments — never on a check reporting
//! fail/warn"), satisfied by relying on the framework default rather
//! than hand-rolling exit-code logic (Tenet 2 — simplicity is the
//! default).
//!
//! The `println!` below each outcome is *not* US-006's human-readable
//! formatter — no color, no polish, just enough to make the check's
//! result observable. It exists because Sprint1Planning's Sprint Review
//! plan and US-003's required real-network smoke test both need `check`
//! to actually show something; US-006 replaces this wholesale, it
//! doesn't build on it.

use portside::checks::captive_portal::CaptivePortalCheck;
use portside::checks::{Check, Context};
use portside::cli::{Cli, Commands};
use portside::engine::run_checks;

use clap::Parser;

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Check { json: _ } => {
            let checks: Vec<Box<dyn Check>> = vec![Box::new(CaptivePortalCheck::new())];
            let outcomes = run_checks(&checks, &Context);

            for outcome in &outcomes {
                println!("{}: {:?}", outcome.name, outcome.result);
            }
        }
    }
}
