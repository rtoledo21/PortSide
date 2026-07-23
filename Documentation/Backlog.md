# Product Backlog — PortSide

**Status:** Living document — Sprint 1 and Sprint 2 stories Ready; Sprint 3, Sprint 4, and cross-cutting stories pending refinement
**Author:** Rick Toledo
**Date opened:** 2026-07-22
**Companion documents:** ProductVision.md · DefinitionOfReady.md · DecisionLog.md · `portside-project-plan.md` (source requirements/architecture)

Per PM-Standards, the Product Backlog is ordered, not prioritized — position is priority. This is a living document, updated at every Backlog Refinement session and every Sprint Review, unlike the one-time Sprint Zero artifacts in `PrePlanning/`. Estimates use the Fibonacci scale (1, 2, 3, 5, 8, 13); any story above 8 points is split before entering a sprint, per the Definition of Ready.

The "Target milestone" column maps each story onto the existing Week 1–4 / Sprint 1–4 breakdown from the Charter for traceability. It is **not** a sprint commitment — actual per-sprint capacity is confirmed in each Sprint Planning document, and per PM-Standards, velocity isn't measured (let alone trusted for forecasting) until Sprint 3.

---

## Summary

**Updated 2026-07-22 per CCR-001** (ChangeControlLog.md): Sprint 1's originally-tagged 18 points exceeded the real ~10-hour capacity available for that week. US-004 and US-005 moved to Sprint 2; everything from Sprint 2 on is now provisional, shifted by however far Sprint 1's actuals land from the original plan. See Sprints/Sprint1Planning.md for the committed Sprint 1 scope.

| Target milestone | Stories | Points |
|---|---|---|
| Sprint 1 — **committed** (Thu 7/23 → Thu 7/30) | US-001, US-002, US-003 | 10 |
| Sprint 2 (provisional) | US-004, US-005, US-006, US-007, US-008 | 18 |
| Sprint 3 (provisional) | US-009 – US-015 | 32 |
| Sprint 4 (provisional, stretch) | US-016 – US-017 | 11 |
| Cross-cutting (target before v1 DoD) | US-018 – US-019 | 4 |
| **Total** | **19 stories** | **75** |

75 points was always a first-pass estimate, not a forecast. It's already been revised once (CCR-001) before Sprint 1 even started, which is exactly what a living backlog is for — this is not a sign of poor planning, it's the plan absorbing a real constraint instead of pretending it doesn't exist. Treat every "Target milestone" past Sprint 1 as provisional until Sprint 1's actuals come in.

---

## Sprint 1 — committed (Thu 2026-07-23 → Thu 2026-07-30) — Ready

Per Sprints/Sprint1Planning.md, only US-001–US-003 are committed (10 pts, matching the real ~10-hour capacity for this sprint). US-004 and US-005 below were originally tagged Sprint 1 and are now Sprint 2 — moved per CCR-001, not deleted from this position by accident.

### US-001 — Core check engine & `Check` trait scaffolding
**Points:** 5 · **Dependencies:** none — foundational
**Given** a check module implementing the shared `Check` trait (`fn run(&self, ctx: &Context) -> CheckResult`)
**When** the engine executes the configured check list
**Then** each check runs independently and returns a `CheckResult` (pass/fail/warn) without requiring any other check to have run first, and a check requiring elevated privileges reports "skipped: insufficient privileges" cleanly rather than crashing when run without `sudo`.

### US-002 — CLI skeleton & argument parsing
**Points:** 2 · **Dependencies:** US-001
**Given** the compiled `PortSide` binary
**When** run as `PortSide check` with no additional flags
**Then** arguments are parsed via `clap`, output defaults to human-readable mode, and the process exits non-zero only on invalid arguments — never on a check reporting fail/warn.

### US-003 — Captive portal detection check
**Points:** 3 · **Dependencies:** US-001
**Given** a known "expect 204" endpoint
**When** PortSide requests it as part of a Tier A run
**Then** a redirect response is flagged fail/warn, a clean 204 response is flagged pass, and the check completes within the Tier A 5-second budget.

### US-004 — DNS resolver sanity check — *moved to Sprint 2, CCR-001*
**Points:** 3 · **Dependencies:** US-001
**Given** the active DNS resolver(s) read from the system
**When** compared against the DHCP-assigned range (and any pinned baseline, once US-008 exists)
**Then** an unexpected resolver — out of range, or an unusual injected secondary resolver — is flagged warn/fail, and an expected resolver is flagged pass.

### US-005 — TLS certificate pinning check — *moved to Sprint 2, CCR-001*
**Points:** 5 · **Dependencies:** US-001
**Given** a small set of known-good HTTPS endpoints and their pinned certificate fingerprints
**When** PortSide connects to each endpoint during a Tier A run
**Then** a fingerprint mismatch is flagged fail (signals a TLS-intercepting proxy) and a match is flagged pass.

---

## Sprint 2 (provisional) — CLI polish + carried-over Tier A checks

Includes US-004 and US-005, moved here from Sprint 1 per CCR-001, alongside the originally-Sprint-2 CLI polish stories. Dates not yet set — depend on Sprint 1's actuals.

### US-006 — Human-readable colored output
**Points:** 3 · **Dependencies:** US-001
**Given** a completed check run
**When** output mode is the default (human-readable)
**Then** each result renders as colored pass/fail/warn text, and a full Tier A run renders in under 5 seconds end to end, including output formatting.

### US-007 — JSON output mode
**Points:** 2 · **Dependencies:** US-001, US-006
**Given** a completed check run
**When** invoked with `--json`
**Then** results serialize via `serde`/`serde_json` into a documented, stable schema suitable for scripting, with no ANSI color codes or human-formatted text mixed into the output.

### US-008 — Per-network config file for known-good baselines
**Points:** 5 · **Dependencies:** US-004, US-005
**Given** a config file specifying a pinned certificate baseline and expected DNS range for a named network
**When** PortSide runs against that network with a config file present (path convention TBD — flag during implementation, not a blocker to starting)
**Then** the DNS sanity and TLS pinning checks compare against the file's baseline instead of only hardcoded defaults, so a repeat visit to a known network doesn't need to re-establish trust from scratch.

---

## Sprint 3 (provisional) — Tier B checks (Not yet Ready — refine before Sprint 3 planning)

### US-009 — Platform abstraction layer (gateway/ARP/DNS lookups, Linux + macOS)
**Points:** 8 · **Dependencies:** US-001
Thin OS abstraction gated behind `cfg(target_os = "linux" | "macos")` for gateway, ARP-table, and DNS lookups — `/proc/net/*` parsing on Linux, `scutil`/BSD `route` parsing on macOS. Acceptance criteria to be written separately per OS during refinement (per Definition of Ready's platform-abstraction rule) — a single generic GWT block is explicitly not acceptable for this story.

### US-010 — Unit test fixtures for platform parsing
**Points:** 3 · **Dependencies:** US-009
Canned fixture text for Linux and macOS ARP-table / route-output formats, so parsing correctness doesn't depend on having both OSes on hand for every test run. Written per the TDD workflow — tests before implementation, confirmed red before US-009's parsing logic goes green.

### US-011 — ARP spoofing detection check
**Points:** 5 · **Dependencies:** US-009
Watches for multiple, differing MAC addresses claiming the gateway's IP. Not Ready until the home-lab environment (US-013) is confirmed available, per the Definition of Ready's Tier B prerequisite.

### US-012 — VPN killswitch verification check
**Points:** 5 · **Dependencies:** US-009
Drops the VPN interface and confirms outbound traffic actually stops rather than silently falling back to the raw interface. Same home-lab prerequisite as US-011.

### US-013 — Home-lab validation environment
**Points:** 5 · **Dependencies:** none (can start in parallel with US-009)
Two VMs (or a spare Pi plus a laptop) on an isolated host-only network: one "attacker" VM running `arpspoof`/`bettercap` to simulate ARP-based MITM; `mitmproxy` used locally to intercept test HTTPS traffic. This is the environment US-011 and US-012 are validated against — sequence it early enough in Sprint 3 that it isn't the last thing standing between "code complete" and "actually verified."

### US-014 — Bridged-adapter Linux VM on Windows host validation pass
**Points:** 3 · **Dependencies:** US-011, US-012, US-013
Confirms Tier B checks still see real gateway/ARP traffic when run inside a bridged- (not NAT-) mode Linux VM on a Windows host — the actual day-to-day configuration for a Windows-hosted user, per the Risk Register.

### US-015 — Integration tests gated behind `--ignored`/feature flag
**Points:** 3 · **Dependencies:** US-011, US-012
Tests requiring real network access, excluded from normal CI runs by default.

---

## Sprint 4 (provisional) — Stretch (Not yet Ready — refine only if Sprint 3 finishes with capacity remaining)

### US-016 — `ratatui` live dashboard
**Points:** 8 · **Dependencies:** US-006, US-007
Replaces the one-shot CLI output with a live terminal dashboard. Explicitly a stretch goal freed up by DEC-003 (dropping native Windows support) — not committed scope.

### US-017 — Packaged builds for Linux and macOS
**Points:** 3 · **Dependencies:** all Sprint 1–3 stories
Release artifacts suitable for distribution via GitHub Releases.

---

## Cross-cutting — target before v1 Definition of Done (Not yet Ready)

### US-018 — README: install instructions + "what this tool does not do"
**Points:** 2 · **Dependencies:** at minimum Sprint 1 complete; ideally Sprint 3 complete for full accuracy
Required by the v1 Definition of Done in `portside-project-plan.md` §8. Explicitly includes the bridged-adapter VM note for Windows-hosted use and an honest "what this tool does not do" section — not just an install guide.

### US-019 — Zero-outbound-calls / no-telemetry verification
**Points:** 2 · **Dependencies:** all check implementations complete
An explicit audit pass confirming no network calls exist beyond the documented checks — this is Charter Goal 3 and part of the v1 Definition of Done, not just an assumption to leave unverified.

---

## Refinement log

| Date | Change | Trigger |
|---|---|---|
| 2026-07-22 | Backlog initialized — 19 stories, 75 points, ordered per `portside-project-plan.md` Requirements/Architecture/Test Plan | Sprint Zero |
| 2026-07-22 | US-004, US-005 moved from Sprint 1 to Sprint 2; Sprint 1 committed at 10 pts (US-001–US-003); Sprint 2+ target-milestone tags marked provisional | CCR-001 — real ~10-hour Sprint 1 capacity vs. original 18-point estimate (see ChangeControlLog.md, Sprints/Sprint1Planning.md) |
