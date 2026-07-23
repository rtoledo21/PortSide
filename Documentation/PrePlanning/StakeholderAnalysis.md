# Stakeholder Analysis — PortSide

**Status:** Complete for Sprint Zero
**Author:** Rick Toledo
**Date:** 2026-07-22
**Companion documents:** ProjectCharter.md · DecisionLog.md

---

## Purpose

Stakeholder identification is a PMBOK initiation-process output performed immediately following charter authorization
`[1]`. For a Type B solo project the register is short, but it is not skippable — the PM-Standards tenet "decisions are
explicit and recorded" applies to who the project serves, not only what it builds. Registering `PortSide`/GitHub
reviewers and the passive third-party network operators explicitly is what keeps a solo project's stakeholder analysis
honest rather than pro forma.

## Stakeholder Register

| ID | Stakeholder | Role / interest | Power | Interest | Engagement strategy |
|---|---|---|---|---|---|
| ST-01 | Rick Toledo | Sponsor, Product Owner, Scrum Master, sole developer, and primary end user (dogfoods the tool while traveling) | High | High | Manage Closely — this is a solo project; the "management" burden is self-discipline (async standups, honest DoR/DoD gates) rather than stakeholder negotiation |
| ST-02 | End users — security-conscious travelers | Consume the pass/fail/warn signal; trust it enough to act on it before doing anything sensitive on an untrusted network | Low (no formal authority over the project) | High (their safety decision depends on PortSide being honest, not just correct) | Keep Informed — accurate CLI/JSON output, an explicit "what this tool does not do" section in the README, changelog on every release |
| ST-03 | Future open-source contributors | Potential issue reports, PRs, forks — not present at v1 but the Apache-2.0 license anticipates them | Low | Medium | Keep Informed — CONTRIBUTING.md and issue templates are not yet created; flag as a Known Gap, not an oversight |
| ST-04 | Security researchers / infosec community | May scrutinize the accuracy of "pass" claims, could responsibly disclose a vulnerability in PortSide itself | Medium (reputational — a credible false-positive/negative claim from this group would be damaging) | Medium | Keep Satisfied — transparent disclaimers ("a signal, not a guarantee"), a responsible-disclosure path (not yet documented — Known Gap) |
| ST-05 | Portfolio reviewers (hiring managers, technical evaluators) | Evaluate Rick's PM and engineering competency through the visible PM artifact set and repo quality | Medium | Medium | Keep Satisfied — this document set exists specifically for this audience; quality and completeness of the PM repository is itself a deliverable |
| ST-06 | Public network operators (hotels, airports, cafes) | Passive, non-consenting third party — PortSide's checks (DNS queries, cert connections, ARP observation) touch their infrastructure indirectly even though it never scans other devices | Low | Low | Monitor — explicitly scoped out via Charter §4 Non-goals ("no audit someone else's network"); this is a risk-avoidance stance, not an engagement relationship |

## Power/Interest grid (narrative)

- **Manage Closely:** ST-01 only — by construction, since every formal Scrum accountability collapses onto one person.
- **Keep Satisfied:** ST-04, ST-05 — both groups have real evaluative power (credibility damage / portfolio judgment)
but limited day-to-day interest in project mechanics.
- **Keep Informed:** ST-02, ST-03 — high or growing interest, little formal power; served through documentation quality
(README, CONTRIBUTING, changelog) rather than direct engagement.
- **Monitor:** ST-06 — lowest power and interest, but not zero-risk; handled through explicit scope exclusion rather
than active engagement, since there is no channel to engage a hotel's network operator anyway.

## Solo-project blind-spot note

Holding every Scrum accountability (ST-01) is the single biggest structural risk in this register — there is no
independent Product Owner to challenge scope, and no separate reviewer to catch a self-serving "looks done to me" call.
Per Engineering Standards Rule 2a, this is why independent test-contract authorship matters more here than on a team
project: it manufactures a second perspective where none exists organically. The PM-Standards solo-format practices
(async written standups, self-demo against acceptance criteria at Sprint Review, written retrospectives) exist for the
same reason — they force an explicit checkpoint rather than letting review happen implicitly and optimistically in the
developer's own head.

## Communication plan

A full Communications Plan now exists at `PrePlanning/CommunicationsPlan.md`, mapping each stakeholder ID above to
information needs, channel, and frequency — not duplicated here. This document only identifies and classifies
stakeholders.

---

## References

**[1]** Project Management Institute. (2021). *A guide to the project management body of knowledge (PMBOK® guide)* (7th
ed.). Project Management Institute. — Stakeholder identification as an initiation-process output.