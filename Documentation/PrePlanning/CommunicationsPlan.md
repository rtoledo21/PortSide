# Communications Plan — PortSide

**Status:** Confirmed — Sprint Zero
**Author:** Rick Toledo
**Date:** 2026-07-22
**Companion documents:** StakeholderAnalysis.md · WorkingAgreement.md · DecisionLog.md

Stakeholder IDs below match StakeholderAnalysis.md. This plan does not repeat each stakeholder's power/interest classification — only what gets communicated, how, and how often.

---

## Communications matrix

| Stakeholder | Information | Channel / format | Frequency | Owner | Notes |
|---|---|---|---|---|---|
| ST-01 — Rick (Sponsor/PO/SM/Dev) | Standups, sprint planning/review/retro notes, decision log entries | Written markdown in `Documentation/` | Daily (standup) · weekly (ceremonies, at 1-week sprint cadence) | Rick | Internal accountability record — see Working Agreement §3–4 for exact format |
| ST-02 — End users | Release notes, README, `--help`/`--json` schema documentation | GitHub Releases + README + CHANGELOG.md (not yet created — see Known Gaps) | Per sprint tag / per release | Rick | Must always carry the "signal, not a guarantee" disclaimer per Charter §5 and DEC-006 |
| ST-03 — Future contributors | Contribution guidelines, issue/PR templates | CONTRIBUTING.md, `.github/ISSUE_TEMPLATE/`, `.github/PULL_REQUEST_TEMPLATE.md` | Established once, before the first external contribution is invited | Rick | **Known Gap — none of these exist yet.** Not created as part of this plan; flagged so it isn't silently forgotten by release time |
| ST-04 — Security researchers | Responsible-disclosure policy | SECURITY.md | Established once, ideally before any public v1 release | Rick | **Known Gap — does not exist yet.** Recommend prioritizing this over ST-03's templates, since a security tool without a disclosure path is a credibility risk with this specific audience (Stakeholder Analysis ST-04) |
| ST-05 — Portfolio reviewers | Overall repository and PM-documentation quality | The `Documentation/` folder and repo itself | Ambient / continuous — no active push | Rick | Passive channel by design — quality of the artifacts *is* the communication |
| ST-06 — Public network operators | None | N/A | N/A | N/A | Deliberately no channel — per Charter §4 Non-Goals, PortSide never engages with or discloses anything to the network operator; this row exists to make the absence of communication an explicit decision, not an oversight |

## Communication methods

Per PMBOK's three communication method types:

- **Push** (sender delivers, no immediate interaction expected): release notes, README updates, CHANGELOG entries.
- **Pull** (recipient accesses at their own initiative): the `Documentation/` folder for portfolio reviewers, the repo's issue tracker for future contributors.
- **Interactive** (real-time exchange): not applicable to this project's current stakeholder set — there is no live chat channel (Slack/Discord) and none is planned, since every stakeholder group's needs are met by push or pull methods above.

## Escalation & decisions

Blocker escalation is governed by Working Agreement §5, not restated here. Every decision that affects scope, process, technical architecture, risk posture, or resourcing is recorded in DecisionLog.md at the time it's made — the Decision Log is itself a communications artifact aimed primarily at ST-01 (future-Rick) and ST-05 (portfolio reviewers evaluating decision-making quality).

## Meeting minutes

PM-Standards requires minutes for every project meeting beyond casual conversation, committed within 24 hours. For a solo project, "meetings" are Sprint Zero planning sessions and sprint ceremonies. No dedicated meeting-minutes file exists yet — **Known Gap**, flagged rather than backfilled with fabricated minutes for sessions that predate this plan.

## Constraints

- No paid communication tooling — everything routes through GitHub's existing free-tier features (Releases, Issues, repo files) plus local markdown files, consistent with the Charter's $0/month budget.
- Single-recipient internal communications (ST-01) don't need a "sender vs. recipient" distinction, but are still written down — the discipline is for future-Rick's benefit and portfolio legibility, not because a second person needs informing.

---

## Known Gaps introduced by this plan

| Item | Owner | Status |
|---|---|---|
| CONTRIBUTING.md, issue/PR templates | Rick | Not started |
| SECURITY.md (responsible disclosure policy) | Rick | Not started — recommended priority over CONTRIBUTING.md given ST-04's stake |
| CHANGELOG.md | Rick | Not started |
| Meeting minutes file/convention | Rick | Not started |

---

## References

**[1]** Project Management Institute. (2021). *A guide to the project management body of knowledge (PMBOK® guide)* (7th ed.). Project Management Institute. — Communications Management Plan structure; push/pull/interactive method classification.
