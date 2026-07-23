# Working Agreement — PortSide

**Status:** Agreed — Sprint Zero
**Author:** Rick Toledo
**Date:** 2026-07-22
**Companion documents:** ProjectCharter.md · ProductVision.md · DefinitionOfReady.md · Backlog.md

This is the "how we work together" document — for a solo project, that means how Rick-as-Sponsor, Rick-as-Product-Owner, Rick-as-Scrum-Master, and Rick-as-Developer hold each other accountable without a second person in the room. Per PM-Standards, this is reviewed and signed before Sprint 1, and updated whenever a retrospective changes how the project actually runs — not treated as a document written once and ignored.

---

## 1. Roles

All four Scrum accountabilities are held by Rick Toledo: Project Sponsor, Product Owner, Scrum Master, and Developer. The risk this creates — no independent voice to challenge scope or self-review — is registered in Stakeholder Analysis (ST-01, "solo-project blind-spot") and mitigated by the specific practices below, not waived.

## 2. Ceremony schedule & timeboxes

Sprint length is 1 week (Decision Log DEC-001). The timeboxes below are the PM-Standards maximums for a *2-week* sprint, kept unchanged here — they're already solo, low-ceremony formats, so compressing them further for a shorter sprint isn't warranted.

| Ceremony | Timebox | Solo format |
|---|---|---|
| Sprint Planning | 2 hours (max) | 45-minute self-review of the sprint planning document |
| Daily Standup | 15 minutes | Async written standup, posted by 09:00 |
| Backlog Refinement | 1 hour | Mid-sprint solo written review — top two sprints kept at Ready per DefinitionOfReady.md |
| Sprint Review | 1 hour | Self-demo against the sprint's acceptance criteria |
| Sprint Retrospective | 1 hour | Written reflection, rotating format (see §4) |

## 3. Daily standup

Answered in writing, by 09:00, every working day the project is active:

1. What did I complete yesterday that contributed to the sprint goal?
2. What will I do today to contribute to the sprint goal?
3. Do I see any impediment that prevents meeting the sprint goal?

A day with no planned project work does not require a standup entry — this project doesn't run 7 days a week by default. Skipped days are not backfilled retroactively; the discipline is in writing it same-day, not in having a complete log.

## 4. Retrospective rotation

"Rotating format" is made concrete here rather than left as a vague instruction. Retros rotate through three formats in fixed order, cycling back to the first after every third sprint:

1. Start / Stop / Continue
2. 4Ls — Liked / Learned / Lacked / Longed for
3. Mad / Sad / Glad

Every retrospective produces exactly one process-improvement action item — specific, owned (by Rick, trivially), and verifiable — per PM-Standards. An action item that can't be checked off later isn't a valid retro output.

## 5. Blockers

A blocker raised in a standup entry gets a same-day resolution time-block — scheduled before the standup entry is considered closed, and logged in that day's written standup. A blocker still open after 24 hours without an explicit escalation note is a process failure, per PM-Standards, even on a solo project — the point of writing blockers down is to stop them from quietly becoming "I'll get to it."

## 6. Mid-sprint scope changes

No scope changes mid-sprint except P0 production incidents (there is no production yet, so in practice this means: none, until v1 ships). Anything else goes to the backlog and enters the next sprint through planning — "I'll just squeeze it in" is explicitly not a process, per PM-Standards.

## 7. Tools of record

| Purpose | Tool | Notes |
|---|---|---|
| Code repository | `github.com/rtoledo21/PortSide` | Existing, public, Apache-2.0 |
| PM documentation | `PortSide/Documentation/` (in-repo) | Per DEC-010 — in-repo rather than a separate `-pm` repo |
| Sprint/task board | **GitHub Projects** (assumed default) | Not yet confirmed — chosen here because it's free and native to the existing repo. Flag if a different tool (Linear, Trello, etc.) is actually in use; this is an assumption, not a logged decision. |
| Git commit convention | `[scope] Imperative summary` per PM-Standards | e.g. `[sprint-01]`, `[backlog]`, `[adr]`, `[retro]`, `[tracking]` — full table in PM-Standards.md, not duplicated here |
| Sprint/scope-baseline tags | `git tag -a sprint-NN` / `scope-baseline-v1` | Per PM-Standards git conventions |

## 8. Definition of Ready / Definition of Done

Not duplicated here. DefinitionOfReady.md governs backlog intake; the Engineering Standards Pre-Merge Checklist is the authoritative Definition of Done for every story, per PM-Standards' explicit instruction not to maintain two DoD lists.

## 9. Decision-making discipline

Every PRD/SCO/PRC/TCH/RSK/RES-category decision is logged in DecisionLog.md at the time it's made, with rationale — not reconstructed later from memory. TCH-category decisions additionally require an ADR before the corresponding code merges.

## 10. Amendments

This agreement is updated whenever a retrospective (§4) produces an action item that changes how the project runs. Amendments are appended with a date and trigger, not silently edited over the original text — same "never delete, supersede" discipline as the Decision Log.

---

## Sign-off

| Role | Name | Signature | Date |
|---|---|---|---|
| Product Owner | Rick Toledo | _______Rick Toledo________ | 2026-07-22 |
| Scrum Master | Rick Toledo | _______Rick Toledo________ | 2026-07-22 |
| Developer | Rick Toledo | _______Rick Toledo________ | 2026-07-22 |

## Amendment log

| Date | Change | Trigger |
|---|---|---|
| 2026-07-22 | Initial version | Sprint Zero |
