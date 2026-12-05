# Self-check 2026-12-05 (12:45 UTC)

Critic: one independent sonnet agent (read-only), 12:40.

## Main duties
- Budget: est ~8-9 % of the 20 % cap at 12:37; 0 opus lanes today; pace ~1.5 %/h. Lane cost is estimated, not summed (gap).
- RC first: RC 11 (demo) open; all other RC lines unchanged.
- Vision card: no new feature work today; demo and stability only.

## Findings (critic, accepted)
- The demo waits on full serial trains (~100 min each): four reds today (keys flake 08:47, sdp hang 11:20, layout-dark-s 11:58). Unrelated flakes hold the demo.
- Longest avoidable wait: 08:47-11:20, a red read as a flake and rerun before a fix lane started.
- Pulse cadence: hourly via send_later works; keep it.

## Findings (critic, rejected)
- "05:18 no new lanes" contradiction: superseded by the owner's 05:27/05:28 orders (decisions-now.md).
- Status lines as chatter: notes.txt is the log, not owner messages.

## Workflow change (one)
Demo off the train path: when demo-hang-r1 hands back with its own full gate green and playbook 9 PASS, the runner records the playbook 3x on that lane head at once, in parallel with t180 (the full train). The video is published from the lane head; the merge follows on t180 green. Saves ~100 min.

## Friction
- Red at an unrelated flake reruns the whole 88-step gate: open, the flake ledger (layout-dark-s, keys Alt+Escape) goes to a haiku flake lane after the demo.
