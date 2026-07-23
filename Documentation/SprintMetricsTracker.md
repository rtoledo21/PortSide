# Sprint Metrics Tracker — PortSide

**Status:** Living document — empty, ready for Sprint 1
**Author:** Rick Toledo
**Date opened:** 2026-07-22
**Companion documents:** Backlog.md · WorkingAgreement.md · QualityPlan.md

Sprint length is 1 week (DEC-001). Per PM-Standards, velocity is not measured until Sprint 3 — the first two sprints include environment-setup overhead that inflates apparent capacity, so Sprint 1 and Sprint 2 numbers are recorded here but explicitly not used to forecast anything.

---

## 1. Velocity & commitment ratio

| Sprint | Committed points | Completed points | Commitment ratio | Notes |
|---|---|---|---|---|
| 1 | — | — | — | Not yet run |
| 2 | — | — | — | Not yet run |
| 3 | — | — | — | First sprint whose velocity counts for forecasting |
| 4 (stretch) | — | — | — | Not yet run |

**Target commitment ratio** (completed ÷ committed): 0.85–1.0, per PM-Standards. Below 0.70 for two consecutive sprints triggers an investigation into estimation accuracy and unplanned work — logged as a Lessons Learned entry (type E) if it happens, not just noted here and forgotten.

**Never manage velocity as a target.** Recorded for planning calibration only — treating it as a performance number to hit inflates story-point estimates and destroys its forecasting value.

## 2. Release forecast

Not applicable until Sprint 3 velocity is known. Formula, once available:

```
Release forecast = remaining backlog points ÷ average velocity (Sprint 3+)
```

Expressed as a sprint range ("Sprint 4–5"), never a calendar date, per PM-Standards. Updated after every Sprint Review once it becomes meaningful.

## 3. Burndown

Created fresh at the planning session for each sprint, updated after every standup entry. Template per sprint (populate once Sprint 1 is planned):

| Day | Ideal remaining (pts) | Actual remaining (pts) | Notes |
|---|---|---|---|
| Day 1 | | | |
| Day 2 | | | |
| Day 3 | | | |
| Day 4 | | | |
| Day 5 | | | |
| Day 6 | | | |
| Day 7 | | | |

**At-risk threshold:** actual remaining > 20% above the ideal line for 2+ consecutive days.
**Behind threshold:** actual remaining > 40% above the ideal line.
**Flat line for 2+ days:** treat as a stuck story — raise it as a blocker per WorkingAgreement.md §5, don't just note it here and keep going.

## 4. Risk register — review cadence only

The actual risk register (five risks, likelihood × impact, mitigations) lives in `portside-project-plan.md` §4 — not duplicated here. This tracker's job is only to record *when* it was last reviewed and whether any score changed:

| Sprint retro | Risk register reviewed? | Any score change (≥6 = action required this sprint) | Notes |
|---|---|---|---|
| — | — | — | Not yet reviewed — first review due at Sprint 1 retrospective |

---

## How to use this tracker

- Fill in "Committed points" the moment a Sprint Planning session commits a set of backlog items — copy the total from that sprint's planning document, don't recompute it here.
- Fill in "Completed points" at Sprint Review, only for stories the Product Owner (Rick) actually accepted — a story that's coded but not accepted does not count, per the Definition of Done.
- Update the burndown after every standup entry, not retroactively at Sprint Review — a burndown reconstructed after the fact defeats its purpose as an early-warning signal.
