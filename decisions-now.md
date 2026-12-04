# Standing owner decisions: time UTC, sentence verbatim -> reading. Full log: answers.md
screened-through: 2026-12-04T15:38:00Z
- 12-04 15:38Z "How can we incteas progress speed?" -> question: levers in chat
- 12-04 15:33Z "65. Still on track. Running on full pace?" -> reading: 65 %; under pace (2.0 vs 2.8 %/h): add QC lane
- 12-04 13:33Z "61%. komntextverlusst, du sollst auf englsich antworten. nachschärfen" -> order: chat in English always; budget 61 % at 13:33
- 12-04 13:07Z "ok, bookeeping so weit möglich aktualiseren, mit remindern. implemenitere ienen gtd oder andern wokflow um diene aktuellen aufgaben im blick zu behalten. automatisiere so viel wie möglich um dich zu disziplinieren und kontextverlust weiter zu reduzieren. drei kern kompoentezn, planen, deligieren, selbstoptimieren. verstanden?" -> order: todo.md (GTD lists, each waiting item with a reminder), tools/todo.py, injected after compaction, checked on commit; plan, delegate, self-optimize
- 12-04 13:01Z "ok, mach 1 und 2 und 3 sofort, 4 später. entscheide solche dineg autonom, warum bist du nicht selber daruf gekommen. brauchen wi wahcthdog damit du gestroben sessions bemerkst?" -> order: train runner lane, pipelined trains, --jobs 4 now; sharding later; decide such process changes alone; questions answered in chat
- 12-04 12:59Z "warum brauchen trains 100 minuten? wie könne wir radikal beschleunigen ohen qualitsverlusst?" -> order: train runner session, pipelined trains, --jobs 4 after flakes; same gate
- 12-04 12:13Z "lass das eine anderen sonnet worker konstant koordinieren, er reported periodisch und du verwaltest nur das backlog und die statusseite und balancierst undere resourcens/fkus" -> order: swarm-7 is a standing sonnet coordinator (waves until stop rule, report per wave); PM: backlog, status, balance
- 12-04 12:10Z "ok, da wir mehr tokens habe als werwratet, darfst du wieter umsetzbare aufgaben aus dem backlog anhen, verusche so viel wie möglich zu erledigen. der qc worker stell die qualität sicher, eventuell dafür auf opus wechsen?" -> order: more backlog lanes (cap 8 from t173b); QC lane opus high, sonnet/haiku subs
- 12-04 09:03Z "save time by postponing reviews. you may go fast foreward now and have a more intense review in the end, follow new dev convetions. rerrad dev bracnh on agens skills repor. the confrim or push back on new rule" -> order: no per-lane review; merge on green gate + Done-when; one review loop (agent_skills dev 2dc0ab3, dev-conventions 4) at the end; confirmed
- 12-04 ~08:38Z "weitermachen weekly limit at 52. deutsche ziet. reset morgen um 5. full pace towards demo." -> order: resume; 52 % used, reset 12-05 05:00 CET = 04:00 UTC; spend the rest on design/demo-playbook.md
- 11-29 11:16Z "Wir haben nicht mehr genügend Tokens übrig. Ich schließe die Arbeit ab, notiere die nächsten Schritte und schätze ab, wie schnell wir zu einem funktionierenden Ding nächste Woche eventuell auch die Arbeit aufnehmen." -> order: stop now; HANDOFF.md with next steps and estimate; script = design/demo-playbook.md (standing, never prune)
- 11-19 06:56Z "Only use stringer models where needed (complex task or planning). Rely on sonnet for routine tasks. haiku fort testing. Agree? Fable bursn tokens extremely fast. Use with goof care. Don't waste our additional time" -> order: opus complex/planning, sonnet routine, haiku tests; Fable by named need


- 11-15 09:27Z week resets Sat 03:59 UTC; "you decide on model and effort and manage the token budget. This is your main job." -> budget is the PM main job (models: 11-19 06:56)
- 11-11 10:31Z "You may released when all clean." -> PM opens CI PR, tags, publishes when rc.md holds
- 11-09 04:24Z "This shall never touch the main branches or dev branches." -> session files only on session-log
- 11-09 08:20Z "You shall use my github email and name as in all previous commits." -> his identity; no AI lines
- 11-09 04:20Z "Fix them instead of working around." -> hooks: never --no-verify
