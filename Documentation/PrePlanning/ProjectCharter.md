# Project Charter — PortSide

**Project type:** B — Portfolio project (per PM-Standards.md artifact table)

**Status:** Approved — signed 2026-07-22 (see §12)

**Author:** Rick Toledo

**Date:** 2026-07-22

**Code repository:** https://github.com/rtoledo21/PortSide

**PM repository:** https://github.com/rtoledo21/PortSide/Documentation — an in-repo subdirectory rather than a separate `[name]-pm` repo, per DEC-010

**Methodology:** Hybrid — PMI process groups for initiation/planning, SCRUM for delivery, **1-week sprints**

**Companion documents:** PM-Standards.md · EngineeringStandards-Rust.md

---

## 1. Authorization

This charter formally authorizes **PortSide** as a project and establishes Rick Toledo as Project Sponsor, Product
Owner, Scrum Master, and sole developer.

## 2. Problem Statement

When joining an untrusted network — hotel, airport, or cafe wifi — there is currently no quick way to check whether the 
network is doing anything hostile (DNS tampering, ARP spoofing / MITM, TLS interception, or a silently failing VPN 
killswitch) before doing anything sensitive on it.

## 3. Goals

- A single static binary, run manually on connecting to a new network, that reports pass/fail/warn on a defined set of
checks in under 5 seconds (Tier A) / ~15 seconds including Tier B.
- Identical behavior across Linux and macOS, for both unprivileged and privileged checks.
- No telemetry, no phone-home behavior. The tool exists to be trusted on hostile networks — it cannot itself introduce a
new trust dependency.

## 4. Non-Goals (v1)

- No native Windows support. Windows users (including the developer, on a Windows host) run PortSide inside a
bridged-adapter Linux VM rather than maintaining a native port.
- No GUI — CLI/TUI only for v1.
- No full packet capture or deep packet inspection — checks are targeted, not a general Wireshark replacement.
- No mobile app — raw socket restrictions on iOS/Android make this a separate, materially larger project.
- No "audit someone else's network" functionality — scope is limited to checking the safety of a network the user is a
guest on, never scanning or fingerprinting other devices on it.

## 5. Success Criteria

`PortSide check`, run on a real hotel/airport network (or inside a bridged Linux VM tethered to that network, if the
host is Windows), returns an accurate, fast, honest answer about whether the network looks safe enough for sensitive
traffic — validated first in a home lab.

## 6. Scope Summary

| Check tier | Privilege | Linux | macOS |
|---|---|---|---|
| Tier A | None required | v1 | v1 |
| Tier B | Elevated (root/sudo) | v1 | v1 |

Tier A: captive portal detection, DNS resolver sanity check, TLS certificate pinning.
Tier B: ARP spoofing detection, VPN killswitch verification.

Full detail lives in `portside-project-plan.md` §2 (Requirements), formalized into the ordered Product Backlog at
`../Backlog.md`.

## 7. High-Level Milestones

Mapped onto the 1-week-sprint methodology adopted in DEC-001:

| Sprint | Milestone | Content                                                                                                              |
|---|---|----------------------------------------------------------------------------------------------------------------------|
| Sprint 0 | Phase 0 (this charter + remaining Sprint Zero artifacts) | Scope, requirements, architecture, risk register finalized. Charter, Stakeholder Analysis, Decision Log formalize it |
| Sprint 1 | Week 1 | Tier A checks — captive portal, DNS sanity, TLS pinning                                                              |
| Sprint 2 | Week 2 | CLI polish — pass/fail/warn human output, `--json` mode, per-network config baselines                                |
| Sprint 3 | Week 3 | Tier B — ARP spoofing detection, VPN killswitch test, home-lab validation incl. bridged-VM-on-Windows configuration  |
| Sprint 4 (stretch) | Week 4 | `ratatui` live dashboard, packaged builds for Linux and macOS                                                        |

## 8. Budget / Resources

**$0/month.** No cloud infrastructure in v1 — distribution is a static binary via GitHub Releases (free tier). No paid
services required. If macOS notarization/code-signing is later pursued for a smoother install experience, that
introduces a one-time Apple Developer Program cost (~$99/year) — not committed for v1; log as a future decision if it
comes up.

## 9. Constraints & Assumptions

- Single developer; no team velocity, no rotating retro facilitator, no independent PO to catch scope drift — see
Stakeholder Analysis §"solo-project blind-spot" for mitigation.
- Windows support is VM-mediated only; assumes this is acceptable to end users, including the developer's own
daily-driver use.
- Repository already exists with an Apache-2.0 license applied — license choice treated as settled, not re-litigated
here.
- Both target platforms (Linux, macOS) ship the `libpcap` plumbing `pnet` depends on — no additional runtime install
assumed on either.

## 10. High-Level Risks

Five risks identified:
* Privilege friction
* ARP false positives
* False confidence from a "pass" result
* Acceptable-use/legal exposure from active probing
* VM network-virtualization masking Tier B signal on Windows hosts.

None are blocking at the charter stage; all have documented mitigations. Full register reviewed at every Sprint Retrospective per PM-Standards.

## 11. Sprint Zero Resolutions

Per PM-Standards, decisions are recorded rather than silently dropped — these two items were open earlier in Sprint Zero and are logged here as resolved, not deleted, for the audit trail.

- **C-1 (RES) — Resolved.** The code repository and the product were briefly named differently (`PortSide` repo vs. a working product name of `Tripwire`). Resolved by renaming the product to **PortSide** to match the existing repository — no repo rename needed. Closed in Decision Log as DEC-008.
- **C-2 (PRC) — Resolved.** The 1-week sprint length (§7) is confirmed via this charter's sign-off (§12) — no separate approval needed.

## 12. Sign-Off

| Role | Name | Signature                  | Date       |
|---|---|----------------------------|------------|
| Project Sponsor | Rick Toledo | _______Rick Toledo________ | 2026-07-22 |
| Product Owner | Rick Toledo | _______Rick Toledo________ | 2026-07-22 |
| Scrum Master | Rick Toledo | _______Rick Toledo________ | 2026-07-22 |

---

## References

**[1]** Project Management Institute. (2021). *A guide to the project management body of knowledge (PMBOK® guide)*
(7th ed.). Project Management Institute. — Charter definition (§1), initiation process group rationale (§1, §11).

**[2]** Schwaber, K., & Sutherland, J. (2020). *The Scrum guide.* Scrum.org. — Basis for the 1-week sprint / SCRUM
delivery framing in §7.