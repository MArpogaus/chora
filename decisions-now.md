# Standing owner decisions: time UTC, sentence verbatim -> reading. Full log: answers.md
screened-through: 2026-12-04T09:10:00Z
- 12-04 09:10Z "one more task for this session: habe an architecture review with opus on high effort review the current state of the project and its impl, as well as a code style reviewer looking at beuty and manatainability of the codebase. the shall just report, you put thier suggestions in backlog prioratize and adress whats seams urgent, agree?" -> order; done: reports in backlog "Code review 12-04", ranked
- 12-04 09:03Z "save time by postponing reviews. you may go fast foreward now and have a more intense review in the end, follow new dev convetions. rerrad dev bracnh on agens skills repor. the confrim or push back on new rule" -> order: no per-lane review; merge on green gate + Done-when; one review loop (agent_skills dev 2dc0ab3, dev-conventions 4) at the end; confirmed
- 12-04 08:47Z "kein bankok mehr. de zeit" -> order: owner-facing times in UTC and German time (CET, UTC+1), no Bangkok
- 12-04 ~08:38Z "weitermachen weekly limit at 52. deutsche ziet. reset morgen um 5. full pace towards demo." -> order: resume; 52 % used, reset 12-05 05:00 CET = 04:00 UTC; spend the rest on design/demo-playbook.md
- 12-04 ~08:40Z "kannst du stal branchen aufräaumen?" -> order: delete stale branches (git proxy refuses deletes; list for the owner)
- 11-29 11:16Z "Wir haben nicht mehr genügend Tokens übrig. Ich schließe die Arbeit ab, notiere die nächsten Schritte und schätze ab, wie schnell wir zu einem funktionierenden Ding nächste Woche eventuell auch die Arbeit aufnehmen." -> order: stop now; HANDOFF.md with next steps and estimate; script = design/demo-playbook.md (standing, never prune)
- 11-29 11:07Z "Das ist nicht das neue Drehbuch, das wir vor etwa 10 Tagen definiert haben..." -> correction: the script is design/demo-playbook.md ("A morning with chora", owner 11-17 11:47/11:54 yes), not tour-v9.md; lost in the 11-17 14:24 re-plan
- 11-29 11:00Z "Okay, das Ziel war eigentlich bis gestern fertig zu sein. Du hast keine Woche mehr Zeit. Die autonome Session war bis gestern angesetzt. Wo stehen wir? Und was ist mit der Tour? Hast du sie in dem Drehbuch aufgezeichnet? Und was fehlt noch, um sie komplett abzuschließen?" -> goal change: session end was 11-28, not 11-30/12-05; wrap up now; question: tour status
- 11-29 10:53Z "Guten Morgen. Wir haben lange nicht mehr miteinander geredet. Gib mir ein Update, wo wir stehen. Ist die Demo abgeschlossen und sind die Ziele erreicht?" -> question: status; F7 and RC not met
- 11-19 07:01Z "OK, go ahead. Note new strategy in mgn notes..." -> order: batched trains (routines.md); opus critic checks PM notes for losses (full: answers.md)
- 11-19 06:56Z "Only use stringer models where needed (complex task or planning). Rely on sonnet for routine tasks. haiku fort testing. Agree? Fable bursn tokens extremely fast. Use with goof care. Don't waste our additional time" -> order: opus complex/planning, sonnet routine, haiku tests; Fable by named need
- 11-19 06:04Z "No, budget is reset and we shall use it up conpkeetl until sat. We agreed on that. How do you adapt to that tho make best out of it?" -> correction (goal change, agreed before): plan to use the whole week to Sat 03:59; 6 lanes full, opus reviews; 06:01Z setup clone -> yes (F27 check at lane start)


- 11-15 09:27Z week resets Sat 03:59 UTC; "you decide on model and effort and manage the token budget. This is your main job." -> budget is the PM main job (models: 11-19 06:56)
- 11-11 10:31Z "You may released when all clean." -> PM opens CI PR, tags, publishes when rc.md holds
- 11-09 04:24Z "This shall never touch the main branches or dev branches." -> session files only on session-log
- 11-09 08:20Z "You shall use my github email and name as in all previous commits." -> his identity; no AI lines
- 11-09 04:20Z "Fix them instead of working around." -> hooks: never --no-verify
