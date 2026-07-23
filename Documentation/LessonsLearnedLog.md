# Lessons Learned Log — PortSide

**Status:** Living document — seeded with Sprint Zero observations
**Author:** Rick Toledo
**Date opened:** 2026-07-22
**Companion documents:** WorkingAgreement.md · DecisionLog.md

Per PM-Standards, lessons are captured continuously — one entry per sprint retrospective at minimum, plus anything notable enough to write down as it happens, not reconstructed from memory at project closure. Type codes: **P** (process), **T** (technical), **E** (estimation), **R** (risk), **S** (stakeholder), **Q** (quality).

---

## Log

| ID | Sprint | Type | Lesson | What happened | Why it matters | Application status |
|---|---|---|---|---|---|---|
| LL-001 | Sprint 0 | P | Lock product/repo naming before generating dependent documents, not after | The product was informally referred to as "Tripwire" through early planning while the GitHub repository was already named `PortSide`. By the time the discrepancy was resolved, the Charter, Decision Log, and Stakeholder Analysis all needed rework to carry the rename consistently. | Renaming cost is non-linear in the number of cross-referencing documents that already exist — cheap to fix before document #2, expensive by document #5. Worth catching naming/identity questions in the *very first* Sprint Zero conversation, before any artifact is written. | Applied — DEC-008 closed, all Sprint Zero docs reconciled to `PortSide` |
| LL-002 | Sprint 0 | P | Surface tooling/structural assumptions explicitly instead of silently defaulting | The sprint board tool (GitHub Projects) and the PM-documentation location (in-repo `Documentation/` subfolder vs. a separate `-pm` repo) were both decided by stated assumption during document generation rather than by an upfront explicit decision. | An unconfirmed assumption baked into a signed-sounding document (Working Agreement) can quietly become "how things work" without ever being a real decision. Catching this at Sprint Zero is cheap; discovering the mismatch once Sprint 1 tooling is already in daily use is not. | Open — PM-repo location confirmed (DEC-010); sprint board tool (GitHub Projects) still unconfirmed as of this entry |

## How to use this log

- Add an entry after every sprint retrospective, even if the "lesson" is small — a log with gaps between sprint numbers is more honest than one padded to look complete.
- An entry with Application status "Open" is not a failure — it's a flag that needs a decision, same spirit as an open item in the Decision Log.
- At project closure, this log is consolidated into the Closure Report (WBS 1.7.1/1.7.2) rather than left as the only record — but it is never deleted or overwritten before then.
