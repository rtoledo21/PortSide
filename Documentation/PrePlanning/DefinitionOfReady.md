# Definition of Ready — PortSide

**Status:** Agreed — Sprint Zero
**Author:** Rick Toledo
**Date:** 2026-07-22
**Companion documents:** ProductVision.md · ProjectCharter.md · Backlog.md

A story is only pulled into a sprint when it is sufficiently prepared to be completed within that sprint. This is the intake-side counterpart to the Definition of Done — which, per PM-Standards, is the Engineering Standards Pre-Merge Checklist and is not duplicated here.

---

## Minimum criteria (all stories)

A story is **Ready** only when every item below is true. If any item is false, the story stays in the backlog and gets refined further — it does not enter a sprint "provisionally."

- [ ] Written as a user story or task with acceptance criteria in **Given/When/Then** format. A story without a GWT criterion is not Ready.
- [ ] Estimated in story points using the Fibonacci scale (1, 2, 3, 5, 8, 13). If it cannot be estimated, it is not Ready — that itself is a signal the story is too vague or too large.
- [ ] Any story above 8 points is split before entering a sprint.
- [ ] Dependencies identified and either resolved or explicitly scoped out. A story blocked on unmerged work from another story is not Ready, no matter how well-written its own acceptance criteria are.
- [ ] Small enough to complete within one sprint (currently 1 week — see Decision Log DEC-001).

## PortSide-specific additions

The minimum criteria above are the PM-Standards floor. These add checks specific to what this project actually builds — a security tool with elevated-privilege checks and cross-platform packet handling — so that "Ready" means something closer to "verifiably completable," not just "well-worded."

- **Privilege/environment prerequisite confirmed for Tier B stories.** Any story implementing or testing a Tier B check (ARP spoofing detection, VPN killswitch verification) is not Ready until the home-lab environment it will be validated against (`portside-project-plan.md` §5 — attacker/victim VM pair, `bettercap`/`arpspoof`, `mitmproxy`) is confirmed available and working. A Tier B story cannot be called "done" against a check that was never actually run against a simulated attack.
- **New-dependency justification drafted, not deferred to PR time.** If a story introduces a new crate not already listed in Decision Log DEC-007, a one-line justification comment (per Engineering Standards' cost/dependency-justification convention) is drafted before the story enters a sprint, not written retroactively during the pre-merge checklist pass.
- **Platform-abstraction stories name both target OSes explicitly.** Any story touching `platform/` (gateway/ARP/DNS lookups) states its Linux behavior and its macOS behavior separately in the acceptance criteria — a single generic GWT block covering "the platform" without naming which OS-specific code path is being tested is not Ready, since the whole point of that module is that the two platforms diverge.
- **Independent test-contract flag set where it applies.** Per Engineering Standards Rule 2a, any story whose implementation clears the "more than a microfunction" complexity bar is flagged in its own acceptance criteria as requiring an independently authored test contract — not deferred to a PR-review afterthought. Simple, single-responsibility stories are exempt by the same rule.

## Backlog refinement cadence

Per PM-Standards, the top two sprints of the backlog must meet this Definition of Ready before each sprint starts — this is a continuous refinement activity, not a one-time gate applied only at Sprint Zero. As of this writing, Sprint 1 and Sprint 2 stories in `Backlog.md` have been written to meet this bar; Sprint 3, Sprint 4, and the cross-cutting stories have not yet been refined to Ready and are marked accordingly.

## Acceptance criteria format (reference)

```
Given [the state of the system / precondition]
When  [the user takes an action, or the check runs]
Then  [the expected outcome — specific enough to verify by test]
```

---

## Confirmation

Agreed as part of Sprint Zero, alongside the Product Vision, on 2026-07-22. Revisit if the sprint length (DEC-001) or the project's risk profile changes materially — not silently reinterpreted story-by-story.
