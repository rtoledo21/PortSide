# ADR-001 — Implementation Language: Rust (single language, static binary)

**Status:** Accepted

**Date:** 2026-07-22

**Deciders:** Rick Toledo

**Related:** DecisionLog.md DEC-002 · ProjectCharter.md Non-Goals · `portside-project-plan.md` §3

---

## Context

PortSide needs:
* To run identically on Linux and macOS
* Perform privileged raw-socket and packet-capture operations (ARP table reads, gateway/DNS lookups) for its Tier B checks
* Ship as a single static binary with no runtime dependencies beyond what both target OSes already provide (`libpcap`)
* Be maintainable by one person on a ~3–4 week timeline.

The project's original planning metadata described it informally as a "Go/Rust" networking app, implying a possible
two-language split had at least been floated before Sprint Zero formalized the scope.

Raw-socket and packet-parsing code is specifically the class of code most exposed to memory-safety bugs in an unsafe
language — this isn't a generic "which language is faster" question, it's that the highest-risk code in the whole
project (Tier B) is exactly where a memory-safety guarantee matters most.

## Decision

Implement PortSide entirely in Rust, as a single static binary per platform (Linux, macOS). There is no Go component.

## Consequences

- **Positive:** one toolchain (`cargo`/`rustup`), one CI pipeline, one lint/format setup (`clippy`/`rustfmt`).
Memory safety by default for the packet-parsing and raw-socket code that needs it most. `pnet` + `libpcap` gives
cross-platform raw packet capture without OS-specific driver installs — this is what makes DEC-003 (dropping native
Windows support, which would have needed Npcap) clean rather than partial. `reqwest` + `rustls` covers the Tier A
HTTP/TLS checks without needing a second language or a second HTTP stack.

- **Negative / risk:** Rust's steeper learning curve and longer compile times versus Go, on a solo timeline — mitigated
by the project's genuinely small scope; this is not a large or unfamiliar codebase. No access to Go's `net` package
conveniences — mitigated by `default-net` and `pnet` covering the equivalent needs in the Rust ecosystem.

- This decision resolves DecisionLog.md DEC-002 and formally supersedes the earlier informal "Go/Rust" framing from
pre-Sprint-Zero project metadata.

## Alternatives considered

Alternate(s): Go Backend + Rust Component Split or Pure Go
Rejected Because: Prioritization on execution speed and safety. At this time, simplicity in the project for the current
deliverables override the current advantages of Go.

Alterate: C/C++
Rejected Because: Unified ecosystem and tooling of Rust as well as the explicit error handling are favored as they
maintains simplicity. 

Alterative: Python with 'ctypes'/'scapy'
Rejected Because: Faster speed and safer concurrency favored over lower learning curve.
---
