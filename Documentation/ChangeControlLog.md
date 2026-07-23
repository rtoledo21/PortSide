# Change Control Log — PortSide

**Status:** Living document — currently empty (no change requests logged yet)
**Author:** Rick Toledo
**Date opened:** 2026-07-22
**Companion documents:** DecisionLog.md · WBS.md · Backlog.md

Per PM-Standards' Perform Integrated Change Control process, every change to scope is formally reviewed, categorized, approved, and recorded here before implementation. This log is distinct from DecisionLog.md: the Decision Log captures *any* significant project decision (including the Sprint Zero scope calls already made — no native Windows, no GUI, no mobile, etc.), while this log specifically tracks changes proposed *after* the scope baseline is set. Nothing in DecisionLog.md needs to be duplicated here retroactively — those decisions predate the baseline.

---

## Category reference

| Category | Description | Process | Approver |
|---|---|---|---|
| **P0 — Emergency** | Security vulnerability, data loss, broken production | Mid-sprint. Immediate approval. Sprint scope adjusted. | Product Owner (Rick) |
| **P1 — High** | Significant new capability or scope expansion | Next sprint. Approval before refinement. | Product Owner (Rick) |
| **P2 — Medium** | Enhancement or clarification of existing scope | Future sprint. Approval at next refinement. | Product Owner (Rick) |
| **P3 — Low** | Minor enhancement, nice-to-have | Future backlog. PO discretion. | Product Owner (Rick) |
| **DEFERRED** | Valid but explicitly deferred to a later version | Documented in Known Gaps / backlog with a target version | Product Owner (Rick) |
| **REJECTED** | Not aligned with vision or too costly | Documented with reasoning, never silently dropped | Product Owner (Rick) |

## Log

| CCR ID | Date raised | Category | Description | Impact assessment | Decision | Date decided | Related WBS / backlog ID |
|---|---|---|---|---|---|---|---|
| CCR-001 | 2026-07-22 | P2 | Sprint 1's originally-tagged scope (US-001–US-005, 18 pts) exceeds the real ~10-hour capacity available for the week | Trimming to US-001, US-002, US-003 (10 pts) keeps Sprint 1 achievable; US-004 and US-005 shift to Sprint 2, pushing Sprint 2's original items (US-006–US-008) to Sprint 3+, and cascading Sprint 3/4 target-milestone tags to provisional | Approved — Sprint 1 committed at 10 pts (US-001–US-003); Backlog.md target-milestone tags updated accordingly | 2026-07-22 | US-004, US-005 (Backlog.md); WBS 1.2.4, 1.2.5 |

## Scope baseline

Per PM-Standards, the Scope Baseline for a hybrid project is the ordered Product Backlog at the point of Sprint 1 commitment, tagged in the repository as `scope-baseline-v1`. Sprint 1 Planning (Sprints/Sprint1Planning.md) committed 10 points (US-001–US-003) on 2026-07-22 — the exact command to apply the tag is in that document §8; it has not been run yet since that's a manual git action, not something applied automatically here. Once tagged, any subsequent change to a committed item or to backlog ordering above it gets logged here rather than edited into Backlog.md silently.

## How to use this log

1. A change request gets an ID (`CCR-001`, sequential) the moment it's raised — even before it's categorized or decided.
2. Row is added immediately with Date raised populated; Decision and Date decided are filled in once resolved.
3. Rows are never deleted. A rejected or superseded CCR stays in the table with its outcome recorded — the same discipline as the Decision Log.
4. A P0 entry gets a same-day resolution per the Working Agreement's blocker-escalation rule, since a P0 is by definition urgent enough to justify a mid-sprint scope adjustment.
