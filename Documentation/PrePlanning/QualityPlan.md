# Quality Plan — PortSide

**Status:** Confirmed — Sprint Zero
**Author:** Rick Toledo
**Date:** 2026-07-22
**Companion documents:** DefinitionOfReady.md · EngineeringStandards-Rust.md · Backlog.md · SprintMetricsTracker.md

This plan does not restate the Engineering Standards Pre-Merge Checklist — per PM-Standards, that checklist *is* the Definition of Done for every story, and maintaining a second list invites the two to drift apart. What follows is the layer above it: what quality means for this specific project, what gets measured, and the one quality dimension that's genuinely unique to a security tool rather than generic software hygiene.

---

## 1. Quality objectives

- **Functional correctness** — every check does what its acceptance criteria say, verified by the Engineering Standards' contract-branch coverage requirement (auth/validation/not-found/happy-path/error, adapted here to pass/fail/warn/skipped-insufficient-privilege).
- **Cross-platform parity** — identical behavior on Linux and macOS is a Charter goal (§3), not a nice-to-have. A check that passes on one platform and silently misbehaves on the other is a quality failure even if both platforms' tests are green in isolation.
- **Performance budgets** — Tier A under 5 seconds, Tier A+B under ~15 seconds (Charter §5). A correct check that blows the time budget doesn't meet Done.
- **Zero undocumented network activity** — no telemetry, no phone-home (Charter §3, DEC-006). This is verified explicitly by US-019 in the backlog, not assumed.
- **Security-check accuracy** — the dimension most software quality plans don't need and this one can't skip: a "pass" result has to actually mean the network is clean, not just that the code didn't crash. See §3.

## 2. Quality assurance — how correctness is built in

- **TDD workflow** (Engineering Standards): stub → failing tests → confirm red → implement to green → refactor. The red step is mandatory, not a formality.
- **Rule 2a independence**: for any unit past microfunction scale, the test contract is authored or reviewed independently of the implementation — a single AI pass does not write both. This matters more here than on a team project, per Stakeholder Analysis' solo-blind-spot note.
- **Lint/format gates**: `rustfmt` and `clippy` clean before any PR is considered ready — part of the Pre-Merge Checklist, referenced not restated.
- **AI-assisted development rules** (Engineering Standards Rules 1–4) apply in full: authorship must be explainable, complexity requires quantified justification, design docs need a human-authored alternatives section (this is why ADR-001 and ADR-002 are required, not optional paperwork), and generated docs/comments are checked against real behavior before merge.

## 3. Quality control — the Tier B validation gate

This is the quality mechanism a typical CRUD app doesn't need. A unit test proves the ARP-spoofing detector's parsing logic is correct against a fixture. It does not prove the detector actually catches a real MITM attempt, or that it doesn't cry wolf on a legitimate multi-gateway hotel network. Per `portside-project-plan.md` §5, Tier B checks are validated against a home-lab environment (US-013) before being trusted:

- **True-positive validation**: the ARP detector must flag the simulated `arpspoof`/`bettercap` attack in the home lab. The VPN killswitch check must flag a real interface-drop-without-traffic-stop scenario. If either fails to flag a real simulated attack, the check is not Done regardless of what its unit tests say.
- **False-positive check**: the same checks must *not* flag the lab's normal baseline traffic. A check that cries wolf constantly gets ignored by users — a false-positive-heavy Tier B check is a quality failure even if it never misses a real attack, per the Risk Register's "ARP false positives" entry.
- **Documented results**: true/false-positive outcomes from the home lab are written down (in the sprint's review notes or an addendum to `portside-project-plan.md` §5) — not just "ran it, looked fine." An undocumented validation pass isn't a validation pass a portfolio reviewer or a future contributor can trust.

This gate applies specifically to US-011 and US-012 (Sprint 3) and is a precondition, per DefinitionOfReady.md, for calling either story Done.

## 4. Roles

Rick holds every quality role — author, reviewer, and validator. There is no independent QA function. The mitigations already logged (Stakeholder Analysis' blind-spot note; Engineering Standards Rule 2a's independent test-contract requirement) are the actual controls here; this Quality Plan doesn't invent a second set on top of them.

## 5. Metrics

Tracked in SprintMetricsTracker.md, not duplicated here: commitment ratio, velocity (not trusted for forecasting until Sprint 3), burndown. The one quality-specific metric that lives outside that tracker is the Tier B true/false-positive record described in §3, since it's a one-time validation outcome per check rather than a per-sprint number.

## 6. Continuous improvement

Per PM-Standards, every retrospective produces one action item. If a retro surfaces a systemic quality gap (e.g., a class of bug that unit tests kept missing), the resulting action item updates either this plan or the Engineering Standards Pre-Merge Checklist — whichever actually owns the gap — rather than accumulating as an unintegrated note in LessonsLearnedLog.md.

---

## References

**[5]** Forsgren, N., Humble, J., & Kim, G. (2018). *Accelerate.* IT Revolution. — Continuous quality via automated gates over end-stage inspection; basis for §2's TDD/lint-gate framing.
