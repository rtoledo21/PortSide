# Work Breakdown Structure — PortSide

**Status:** Baseline — Sprint Zero
**Author:** Rick Toledo
**Date:** 2026-07-22
**Companion documents:** ProjectCharter.md · Backlog.md · DecisionLog.md

Per PM-Standards, the hybrid equivalent of a PMBOK Scope Baseline is the ordered Product Backlog at the point of Sprint 1 commitment — so this WBS is deliberately not a re-derivation of every backlog story at the same granularity. It exists for the layer Backlog.md doesn't provide: a PMBOK-formal, portfolio-legible decomposition down to work-package level, with a dictionary. Where a work package corresponds 1:1 to a backlog story, the WBS Dictionary cross-references the story ID rather than restating its acceptance criteria.

---

## 1. Decomposition

```
1.0  PortSide v1
├── 1.1  Initiation & Planning (Sprint Zero)
│   ├── 1.1.1  Project Charter
│   ├── 1.1.2  Stakeholder Analysis
│   ├── 1.1.3  Product Vision
│   ├── 1.1.4  Decision Log (founding decisions)
│   ├── 1.1.5  Product Backlog
│   ├── 1.1.6  Definition of Ready
│   ├── 1.1.7  Working Agreement
│   ├── 1.1.8  Work Breakdown Structure (this document)
│   ├── 1.1.9  Communications Plan
│   ├── 1.1.10 Quality Plan
│   └── 1.1.11 Sprint 1 Planning document
│
├── 1.2  Tier A Security Engine (Sprint 1 — Week 1)
│   ├── 1.2.1  Core check engine & Check trait
│   ├── 1.2.2  CLI skeleton & argument parsing
│   ├── 1.2.3  Captive portal detection check
│   ├── 1.2.4  DNS resolver sanity check
│   └── 1.2.5  TLS certificate pinning check
│
├── 1.3  CLI Output & Configuration (Sprint 2 — Week 2)
│   ├── 1.3.1  Human-readable colored output
│   ├── 1.3.2  JSON output mode
│   └── 1.3.3  Per-network config file (known-good baselines)
│
├── 1.4  Tier B Security Engine & Platform Layer (Sprint 3 — Week 3)
│   ├── 1.4.1  Platform abstraction layer (Linux + macOS)
│   ├── 1.4.2  Platform-parsing test fixtures
│   ├── 1.4.3  ARP spoofing detection check
│   ├── 1.4.4  VPN killswitch verification check
│   ├── 1.4.5  Home-lab validation environment
│   ├── 1.4.6  Bridged-adapter Linux VM (Windows host) validation pass
│   └── 1.4.7  Gated integration tests
│
├── 1.5  Packaging & Polish (Sprint 4 — Week 4, stretch)
│   ├── 1.5.1  `ratatui` live dashboard
│   └── 1.5.2  Packaged builds (Linux + macOS)
│
├── 1.6  Documentation & Release Readiness (cross-cutting)
│   ├── 1.6.1  README + "what this tool does not do"
│   ├── 1.6.2  Zero-outbound-calls / no-telemetry audit
│   ├── 1.6.3  ADR-001 — language architecture decision
│   └── 1.6.4  ADR-002 — dependency selection decision
│
└── 1.7  Project Closure
    ├── 1.7.1  Lessons Learned consolidation
    ├── 1.7.2  Final retrospective
    └── 1.7.3  Closure Report
```

## 2. WBS Dictionary

| WBS ID | Name | Description | Deliverable / exit criteria | Related backlog story | Owner |
|---|---|---|---|---|---|
| 1.1.1 | Project Charter | Formal authorization of the project | Signed charter | — | Rick |
| 1.1.2 | Stakeholder Analysis | Register of who has a stake and how much power/interest | Completed register | — | Rick |
| 1.1.3 | Product Vision | Elevator pitch + Product Goal | Confirmed vision doc | — | Rick |
| 1.1.4 | Decision Log | Founding PRD/SCO/PRC/TCH/RSK/RES decisions | Log initialized, DEC-001–010 recorded | — | Rick |
| 1.1.5 | Product Backlog | Ordered, estimated stories | 19 stories, top 2 sprints Ready | — | Rick |
| 1.1.6 | Definition of Ready | Intake criteria for sprint entry | Agreed DoR | — | Rick |
| 1.1.7 | Working Agreement | Team norms (solo formats) | Signed agreement | — | Rick |
| 1.1.8 | WBS | This decomposition + dictionary | Baseline WBS | — | Rick |
| 1.1.9 | Communications Plan | Stakeholder communication matrix | Completed plan | — | Rick |
| 1.1.10 | Quality Plan | Quality gates beyond the Pre-Merge Checklist | Filed — `PrePlanning/QualityPlan.md` | — | Rick |
| 1.1.11 | Sprint 1 Planning | First sprint's committed scope | Filed — `Sprints/Sprint1Planning.md` | — | Rick |
| 1.2.1 | Core check engine & Check trait | Shared trait + engine that runs independent checks | Compiles, engine dispatches checks, privilege-skip handled | US-001 | Rick |
| 1.2.2 | CLI skeleton | Argument parsing via `clap` | `PortSide check` runs, exits correctly on bad args | US-002 | Rick |
| 1.2.3 | Captive portal detection | "expect 204" check | Pass/fail/warn within Tier A budget | US-003 | Rick |
| 1.2.4 | DNS resolver sanity check | Resolver-range comparison | Pass/fail/warn against DHCP range | US-004 | Rick |
| 1.2.5 | TLS certificate pinning | Fingerprint comparison against pinned baseline | Mismatch flagged fail | US-005 | Rick |
| 1.3.1 | Human-readable colored output | Default output formatting | Colored pass/fail/warn, under 5s | US-006 | Rick |
| 1.3.2 | JSON output mode | `--json` schema | Valid, stable JSON, no ANSI codes | US-007 | Rick |
| 1.3.3 | Per-network config file | Known-good baseline config | DNS/TLS checks read config baseline | US-008 | Rick |
| 1.4.1 | Platform abstraction layer | Gateway/ARP/DNS lookups, Linux + macOS | `cfg`-gated module, both OS paths covered | US-009 | Rick |
| 1.4.2 | Platform-parsing test fixtures | Canned ARP/route output | Fixtures exist for both OSes, tests red before US-009 green | US-010 | Rick |
| 1.4.3 | ARP spoofing detection | Multiple-MAC-for-gateway-IP detection | Detects simulated MITM in home lab | US-011 | Rick |
| 1.4.4 | VPN killswitch verification | Interface-drop / traffic-stop check | Detects silent fallback in home lab | US-012 | Rick |
| 1.4.5 | Home-lab validation environment | Attacker/victim VM pair | Environment stood up and usable | US-013 | Rick |
| 1.4.6 | Bridged-VM-on-Windows validation | Confirms Tier B signal survives VM networking | Validated on bridged adapter | US-014 | Rick |
| 1.4.7 | Gated integration tests | Real-network tests behind `--ignored`/feature flag | Excluded from default CI, runnable on demand | US-015 | Rick |
| 1.5.1 | `ratatui` live dashboard | Live TUI replacing one-shot output | Stretch — only if Sprint 3 has capacity | US-016 | Rick |
| 1.5.2 | Packaged builds | Release artifacts, Linux + macOS | Available via GitHub Releases | US-017 | Rick |
| 1.6.1 | README | Install instructions + non-goals disclaimer | Matches v1 Definition of Done | US-018 | Rick |
| 1.6.2 | No-telemetry audit | Confirms zero undocumented outbound calls | Audit pass documented | US-019 | Rick |
| 1.6.3 | ADR-001 | Rust-only vs. Go+Rust vs. other, with rejected alternatives | ADR filed per Engineering Standards Rule 3 | — (DEC-002) | Rick |
| 1.6.4 | ADR-002 | Dependency/crate selection | ADR filed | — (DEC-007) | Rick |
| 1.7.1 | Lessons Learned consolidation | Roll-up of per-sprint retro lessons | Consolidated log at closure | — | Rick |
| 1.7.2 | Final retrospective | Project-level retro | One final action item, portfolio-facing | — | Rick |
| 1.7.3 | Closure Report | Formal confirmation objectives were met | Closure Report filed | — | Rick |

## 3. Notes on scope control

Per PM-Standards, every addition to scope is processed through change control, not silently absorbed. Any new work package added after this baseline is logged in the Change Control Log (pending) with a category and approval, and this WBS is updated to reflect it — the WBS is not a static artifact frozen at Sprint Zero, but changes to it are visible, not silent.

---

## References

**[1]** Project Management Institute. (2021). *A guide to the project management body of knowledge (PMBOK® guide)* (7th ed.). Project Management Institute. — WBS and WBS Dictionary as Scope Baseline components.
