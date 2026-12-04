## Notepad window vanished after dragging its title onto the taskbar
kind: issue
persona: Murat, tech 1, mouse and few keys
flavor: xp
severity: high
task: free
check: none
steps: 44,45
expected: window minimises or stays
actual: no Notepad window; taskbar button remains, not recoverable within the cap
evidence: media/2026-12-04/swarm-7/w1-murat/shots/021.png
status: new

## Start > Terminal opens a foot window as root, titled foot
kind: issue
persona: Murat, tech 1, mouse and few keys
flavor: xp
severity: high
task: T2
check: none
steps: 16-18
expected: a Terminal window titled Terminal
actual: window titled "foot", prompt root@vm
evidence: media/2026-12-04/swarm-7/w1-murat/shots/009.png
status: new

## My Documents and My Computer show Linux/config errors
kind: issue
persona: Murat, tech 1, mouse and few keys
flavor: xp
severity: medium
task: T2
check: none
steps: 10-15
expected: folder windows open
actual: balloon "Cannot open thunar", then hint to set file_manager in chora-xp.yaml
evidence: media/2026-12-04/swarm-7/w1-murat/shots/008.png
status: new

## Notepad opens late with a terminal look and locale warning
kind: issue
persona: Murat, tech 1, mouse and few keys
flavor: xp
severity: medium
task: T1
check: none
steps: 4-6
expected: white XP Notepad promptly
actual: appears one look late, dark body with "'C' is not a UTF-8 locale" (harness stand-in)
evidence: media/2026-12-04/swarm-7/w1-murat/shots/004.png
status: new

## Helper answers Hello to a question
kind: issue
persona: Murat, tech 1, mouse and few keys
flavor: xp
severity: medium
task: T3
check: none
steps: 30-34
expected: a sensible reply
actual: "Hello" (stand-in helper)
evidence: media/2026-12-04/swarm-7/w1-murat/shots/017.png
status: new

## Minimise and restore leave ghost artifacts
kind: issue
persona: Murat, tech 1, mouse and few keys
flavor: xp
severity: low
task: T2
check: none
steps: 19-23
expected: clean minimise and restore
actual: warped Notepad outline over foot; stuck thumbnail strip above the taskbar after restore; settle after a look
evidence: media/2026-12-04/swarm-7/w1-murat/shots/012.png
status: new

## Stray yellow squares left on the desktop
kind: ux
persona: Murat, tech 1, mouse and few keys
flavor: xp
severity: low
task: free
check: none
steps: 7,25
expected: only the pointer
actual: yellow squares remain where clicked
evidence: media/2026-12-04/swarm-7/w1-murat/shots/014.png
status: new

## Volume menu choice gives no visible feedback
kind: ux
persona: Murat, tech 1, mouse and few keys
flavor: xp
severity: low
task: T4
check: none
steps: 38-40
expected: icon or level shows the new volume
actual: menu closes, nothing shows 75 percent
evidence: media/2026-12-04/swarm-7/w1-murat/shots/019.png
status: new
