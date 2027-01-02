# Verdict of the judge (JUDGE.md; only the last one, older ones are in git)

Given: 2027-01-02T04:40Z
Since: 2027-01-01T04:38Z
Verdict: CORRECT

1. **Target.** All 25 commits on dev serve goal 1 or its tests. Six (d02d40451, e2181b083, 8cb33bba7, e85a696b6, 0ea18b1a2, 4d9a6f414) repair looks side by
   side with `--output`, which the session calls "never the default": scope of 1.0, not the ZBook.
2. **Repeated.** The owner wrote nothing. Their yes of 12-30 to delete the swarm branches "at the end" is open: the swarm ended 22:14, 58 branches are on
   origin, its sessions are not archived.
3. **Truth.** The hand-over says image-based Fedora "yes" and that `rollback` "goes back". The tester had reported: first install with downloads, rollback
   and a login there not tried. The owner was told only about rollback; `docs/install.md` states it as fact. "Tested on the last code: one full local
   round": that round ran on 9cac437ac, five commits earlier.
4. **Code.** `scene.rs:153` (construct) repeats the focus query of `held_by_another_look` (kit). `record_subscribed` has one user. Four tests build the same
   scene by hand.
5. **Books.** PLAN "State": the second wave still "replays"; four questions are left, the hand-over has twelve.
6. **Pace.** "Only what `reach.py` names" was ticked for group 24. Groups 25 to 33 then had eight local rounds: 144 gates, 24 tours. For group 33 it names 4
   gates; 15 and two tours ran. The only red was in a gate it names. 1a135b688 removed the rule from PLAN. 54 status messages went to a silent owner.

- [x] 2027-01-02 Correct hand-over lines 5, 27 and 32 and the rollback sentence in `docs/install.md` (docs only); give the command for a ZBook without a
  layered chora too; tell the owner what was not tried. Done: hand-over, docs on dev (a0bf4baea), owner told 01-02 04:47.
- [x] 2027-01-02 Archive the swarm sessions; delete all `swarm/*` branches except `construct-back` and `render-sleep`, after checking that each draft left
  out is saved. Saved: `archive/swarm-drafts.bundle.gz` holds all 58 heads (`gunzip`, then `git fetch FILE 'refs/remotes/origin/swarm/*:refs/heads/old/*'` in a clone with dev). All 25 sessions are archived; I looked at two that reported
  unpushed work only after that: nothing of worth, the rejected draft c4e8f22b. **Not deleted:** GitHub access here refuses it (403), no way around it was tried; the
  command for the owner stands in the hand-over.
- [x] 2027-01-02 Write into RULES, test level 1: no local tours or gates beyond `reach.py` without a noted reason. Done.
- [x] 2027-01-02 Correct PLAN "State". Done.
- [x] 2027-01-02 Put the three code leftovers of 4 into `january.md`; no code change now. Done.
