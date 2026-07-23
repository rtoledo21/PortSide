# Product Vision — PortSide

**Status:** Confirmed — Sprint Zero
**Author:** Rick Toledo
**Date:** 2026-07-22
**Companion documents:** ProjectCharter.md · StakeholderAnalysis.md · DecisionLog.md

---

## Vision statement

**For** travelers who connect to untrusted public wifi — hotel, airport, and cafe networks —
**who** currently have no fast way to check whether that network is doing anything hostile before doing anything sensitive on it,
**PortSide is** a single static command-line binary for Linux and macOS
**that** runs a defined set of network-security checks — DNS tampering, ARP spoofing/MITM, TLS interception, and silent VPN killswitch failure — and reports pass/fail/warn on each in under 5 seconds unprivileged, under ~15 seconds including privileged checks.
**Unlike** a full packet-capture tool (Wireshark-class), a general port scanner, or simply trusting a VPN without independently verifying it is working,
**PortSide** is scoped narrowly to the user's own connection, introduces no telemetry or phone-home behavior of its own, and gives an honest supplementary signal rather than a false sense of total security.

## Product Goal

Per the 2020 Scrum Guide, the Product Goal is the long-term objective the Scrum Team works toward, and every Sprint Backlog item should move the product toward it. For PortSide:

> Give a traveler an accurate, fast, honest answer — from a tool that itself introduces zero new trust risk — about whether an untrusted network is safe enough for sensitive traffic.

Every story pulled into a sprint should be evaluated against this goal: does it make the pass/fail/warn signal more accurate, faster, or more trustworthy? If not, it belongs in a later version or off the backlog entirely (see Decision Log for what has already been explicitly excluded).

## Why this, why now

The problem is personal and immediate: a traveler on hotel/airport/cafe wifi has no quick, trustworthy way to sanity-check the network before doing anything sensitive on it. It is also a genuine portfolio piece (Type B) — a small, well-scoped Rust CLI tool with a real security use case, real architectural decisions (Tier A/B privilege separation, cross-platform abstraction), and a real risk register (see Decision Log DEC-002 through DEC-006 for the scope decisions that keep it small and honest rather than sprawling into a general network-auditing tool).

## What success looks like

Running `PortSide check` on a real hotel or airport network — or inside a bridged-adapter Linux VM tethered to that network, if the host is Windows — returns results the user actually trusts enough to act on, because the checks were validated first against a known-hostile home lab setup (see `portside-project-plan.md` §5) before ever being relied on in the field. Concretely:

- Tier A completes in under 5 seconds; Tier A + Tier B in under ~15 seconds.
- Behavior is identical on Linux and macOS.
- Zero outbound network calls beyond the specific, documented checks.
- A "pass" result is honest about its own limits — see the Charter's explicit disclaimer framing (DEC-006 and the Risk Register's "false confidence" entry): this is a signal, not a guarantee.

## What this vision deliberately excludes

Full scope boundaries are recorded once, in the Project Charter (§4, Non-Goals) and the Decision Log (DEC-003 through DEC-006), and are not repeated here in full — this document states the destination; the Charter and Decision Log record the boundary lines and why they're drawn there. In short: no native Windows port, no GUI in v1, no mobile app, no auditing of devices the user doesn't own or administer.

## Confirmation

This vision was written and confirmed as part of Sprint Zero, alongside the Project Charter, Stakeholder Analysis, and Decision Log, on 2026-07-22. It should be revisited if the Product Goal itself changes — not reworded quietly to match whatever the backlog happens to contain that week.

---

## References

**[2]** Schwaber, K., & Sutherland, J. (2020). *The Scrum guide.* Scrum.org. — Product Goal as a Scrum commitment guiding Product Backlog ordering.
