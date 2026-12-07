# Looks of chora-notify

One asset folder for each look whose notices do not wear the neutral card,
named as the HUD folder of the look: `chora-notify --look NAME=DIR` loads
it when `assistant.look {folder}` of the HUD host names `NAME`; `NAME-dark`
is the folder of the look in the dark theme. The xp look has its folder in
`flavors/xp/assets/notify`, which stays Luna in the dark theme.

| Folder | Look |
|--------|------|
| `construct`, `construct-dark` | the colours and the font of the chat of the construct HUD, rounded corners |
| `mc`, `mc-dark` | the page of mc: paper, one rule, square corners, the reading face of the page |
| `tiling`, `tiling-dark` | the chat of the tiling HUD: white or ink card, a rule, corners of 10 |

Each folder has the keys of `../assets/values.yaml` and the close button of
the neutral folder.
