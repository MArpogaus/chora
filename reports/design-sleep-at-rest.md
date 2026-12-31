# The core sleeps at rest (design of the performance session, 12-31, measured at 592b5b791)

**Why.** With nothing to draw the core still goes through the scene once per frame and screen: headless.rs has an endless timer; in tty.rs `render` starts
the next timer after each frame without damage; winit the same. No client asks for it. So the laptop has these rounds too, at the rate of its panel.

| at rest, 6 windows, 60 s | core now | core asleep (trial) |
|---|---|---|
| construct, one / two screens | 4.4 / 6.6 % | 0.5 / 0.7 % |
| mc | 3.8 / 5.9 % | 1.1 / 1.8 % |
| tiling | 4.0 / 4.6 % | 0.5 / 0.8 % |
| xp | 2.4 / 3.1 % | 0.3 / 0.4 % |

**Rule.** Every wake of the event loop that is not the frame timer means "maybe dirty": it arms the timer. After 3 rounds without damage in a row it is not
armed again. An animation that changes something keeps it going; one without properties gets one timer at its end. The beat of the watchdog, once a second,
gives 3 rounds too, so a missed cause shows a second late at most. One rule for headless, winit and tty; an environment variable turns it off.

**Can break.** The last step of an animation shows a second late when the 3 rounds before it had no damage: the count goes back to 0 when an animation
moved or ended. Animations jump at their start (time since the last wake: set `animated_at` to now when nothing ran); frame callbacks of hidden windows and
the 2 s of unused textures (need the beat); virtual outputs draw every second round (hence 3); tty: an error must keep the rounds going (GPU reset, VT).

**Tests.** Rounds in 3 s at rest below 15; a 2 s animation after a sleep has lost less than 50 ms; a hidden window gets its callback within 1.5 s; a commit, a
pointer move and a scene.apply after a sleep are in the next round; a limit of rounds per look; the same count on vkms.

**State.** Drafted on a branch of its own, not on dev before 3 January: it is the frame path of the real screen. To be tried on the ZBook first.
