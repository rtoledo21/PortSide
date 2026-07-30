//! @file lib.rs
//!
//! PortSide core library: the `Check` trait contract and the engine that
//! dispatches a list of checks and collects their results. Individual
//! check implementations (captive portal, DNS sanity, TLS pinning, ...)
//! and CLI wiring build on top of this in later Sprint 1/2 stories.
//!
//! @layer       Library root
//! @depends     None
//! @consumed-by main.rs (US-002); checks/*.rs (US-003+)

pub mod checks;
pub mod cli;
pub mod engine;
