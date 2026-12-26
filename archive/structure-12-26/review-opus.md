# Review of the draft: the code (Opus)

I read the code at ce0ee6793 and built or ran nothing. "Unsure" marks what I could not prove by reading.

## 1. Verdict

**Accept with changes.** The structure (section 1), the rule (section 3) and not landing ce0ee6793 are right, and the code supports them. The tiling resize in 5.3 does not work as written, step 4 hides a second behaviour change and should leave the time before 3 January, and dropping the stacking core must be put to the owner as a question of its own.

## 2. Findings, by weight

**F1. Resize through `asked` and `Placement.size` breaks in tiling. Send the size directly.**
The draft names `cover` as the only trap. There are three, and all follow from giving a floating window a `Placement.size`, which is `None` today:

- `holding` (`plugins/chora-tiling/src/windows.rs:327`) keeps a window at its old place and frame until the committed size *equals* the asked one, for up to 300 ms (`HOLD`, `:20`). A client that rounds never matches. Foot would resize in jumps of about 300 ms.
- `placement` sets `frame: size.or(window.size)` (`wm.rs:1277`). Border, clip, `window_at` and the drag target then use the asked size. If `asked` stays after the end, a rounded terminal keeps a bare strip inside its border for good.
- `cover` (`windows.rs:180`), as the draft says.

*Change:* do what xp does. The pull lives in `Tiling`, not in `wm::Window`:

```
frame due:  Configure{id, size: target, states: sent.states}     // Placement.size stays None
commit:     wm.set_size(id, size); window.at = pinned(..) - area; relayout()
```

`asked` in the window, its lifetime rules and the `cover` exception all go away.

**F2. "`asked` must stay after the end" is contradicted by xp.**
xp sends `size: None` for every window that is not maximised (`plugins/chora-xp/stack/src/window.rs:133-149`), on every focus change (`wm/windows.rs:152`), so also right after a resize. Tiling's floating windows get `None` today too. Unsure for every client, but xp has the same exposure already.
*Change:* delete the paragraph. Test it with one real terminal.

**F3. The opposite edge will not stay fixed in tiling, for two more reasons.**
- *Animation.* With `animations: true` (`tiling.yaml:30`) each change of place is a 220 ms `Animate` (`dress.rs:260`). Each change of frame animates clip and border and scales the surface (`commands.rs:202-259`). On a left or top pull the size jumps and the position glides.
- *Clamp.* `float` moves a window back into the work area using its width (`wm.rs:1226`). Pull the right edge past the area and the *left* edge moves.

*Change:* run the relayout of a pull with `still = true`, as `retheme` does (`overlay.rs:142`), and limit the target to the work area before asking. Add a test for each.

**F4. The shared end condition carries a defect of xp into tiling.**
`released && size == asked` never becomes true for a client that rounds. xp has this today (`wm/resize.rs:121`): the resize stays set until the next press on a node of xp (`wm/press.rs:26`) or until the window goes (`wm/windows.rs:283`). Until then any later commit with a new size runs `anchor` and puts the window back at the old corner, also after an agent moved it with `move_to_output` (`windows.rs:452`), which does not clear it. In tiling, which is driven by keys, there is often no next press.
*Change:* also end the pull when the look places the window for any other reason (tile, maximise, fullscreen, minimise, move, give, forget, output gone) and on a new press. No timer is needed. Fix xp in the same commit, with a red test: a commit of 5 pixels less than asked, then a move, then another commit.

**F5. Step 4 misses a second difference, in the most sensitive area.**
The draft says the only difference is that xp forgets the focus when the surface is destroyed. There is another:
- `dispatch.rs:37` calls `self.focus.hear(&event)` *before* `focus_moved`.
- `focus_moved` first reads `left_foreign = self.focus_away()` from the *old* `core_focus` (`wm/keys.rs:371`), which is replaced only at `:387`.

If `focus_away` asks `Focus::core()`, it already sees the new value. `left_foreign` is then wrong, and the desktop icons do not get the keys back after a window of another look loses them.

Also, 14 lines in `wm/hosted.rs` set `core_focus` or `key_node` directly. The fields in `Focus` are private, so those tests must be rewritten in the same commit, which weakens them as a net. And step 4 does not end "each focus fix twice": the doubled D119 rule goes only with step 8.
*Change:* move step 4 behind 3 January and join it with step 8. Risk: high, not medium.

**F6. Dropping the stacking core overrides recorded words of the owner without asking.**
`RULES.md:53`, under "decided": "the stacking core comes next". `PLAN.md:64`, under binding answers: "Second user of the stacking core: only tiling". Section 7 drops plan steps 3 (b), (e) to (g) and 4 in one sentence, and none of the four questions asks about it. I agree with dropping it, but it is the largest decision here.
*Change:* make it question 1 (section 7).

**F7. The interfaces are excerpts but do not say so.**
`Focus` has 22 public methods and three public fields that the looks read and write. The draft lists 8 methods. Missing are `take` and `lose`, which flow 5.1 uses, and `core`, `taken_by_other` and `on_node_of`, which step 4 needs. `Book` lacks `keep` (restart), `confirm`, `has`, `origin`, `hears`, `released`, `with_groups`, `with_legacy`, and the type `Created`.
*Change:* list all, and mark which stay, go or become private.

**F8. The rule for the kit is wider than its check, and its wording is wrong.**
- "Only what two *looks* use" forbids `chat`, `ask` and `desktop_entry`, whose users are the assistant, voice, or one look and a service. Say "two plugins or services".
- The check covers only `kit::wm`. W4 misses `icons` (599 lines): among plugins only xp uses it, directly and through `chora_draw::icons`. It is larger than `geometry` and `modes` together (527).
- Looks import `wm::{Book, Change, ..}` through re-exports (`wm/mod.rs`), so a search for module names misses `book`.

*Change:* fix the wording. Report the whole kit, block only `wm`, and resolve the re-exports.

**F9. Step 3 is larger than its row says.** It also needs:
- a new action: `drags` accepts only `System::Drag` (`drag.rs:119`);
- the default binding, the key list, the Mouse line and `configuration.md:355`;
- a wake-up for the pull (`overlay.rs:19`) and a gate in `serve` (`main.rs:683`), which today runs frames only for effects;
- an early return in the `InputMoved` arm, which otherwise ends in `relayout` (`main.rs:1083`);
- a filter: "does not tile" includes maximised and fullscreen windows, which must refuse the pull.

`last_move` joins only `PointerMoved` (`runtime.rs:666`), so the "newest target, once per frame" of xp is required here. Risk for tiling: medium. Size M is right.

**F10. The order of steps 1 and 2 is wrong.** Several sentences that step 1 corrects exist only in ce0ee6793 (`wm/stacking.rs:1`, `xp-split.md:27`, the new text of D73 and of `roadmap.md:297`). On dev the roadmap still says "as a program". Drop the commit first, then correct the words on dev.

**F11. Small things.**
- xp's `Wm` has 64 fields, not 62.
- Tiling can use about 35 of the 75 lines in `edges.rs`, because `edges_at` stays in xp.
- Flow 5.2: without a claimant a tiling window does not stay where it is. It goes back to the middle (`unplace`, `drag.rs`).

## 3. The four flows on unhappy paths

| Case | xp | tiling, as drafted |
|---|---|---|
| Client commits another size | place right, end never comes (F4) | breaks (F1); works with direct sending |
| Window closes during a drag or resize | cleared (`windows.rs:280-285`) | `forget_window` does not clear `dragged`; harmless today, but the pull must be cleared there and for `Why::Detached` |
| Hand-over fails | window kept, focus back | the same; after a drag also centred |
| Slow client | a transaction with `Configure` waits up to 150 ms for the commit (`transaction.rs:46`), then the client counts as late | same; the look is blocked meanwhile, so one `Configure` per frame is a must |
| Virtual output, cube face | a resize skips `held_on_a_face` (`pointer.rs:180` returns before `:188`), so leaving the face may jump | no guard; unsure, test once |
| Scale other than 1 | sizes are logical, fine | fine |
| Injected event | dropped by `hears` | the same |
| Restart in the middle | pull lost, size stays | direct sending leaves nothing to restore |

## 4. Claims that hold

- `chora` links only `chora-scene`, also for tests; `chora-scene` links nothing of ours.
- The "used by" table for `book`, `focus`, `open`, `kept`, `stack`, `stacking`; `Rules::modal` has no production caller; `Change::Outputs` is ignored by all four looks; both `Policy` implementers ignore `why`; `Geometry` has one implementation.
- 912 lines, 586 without tests. No cascade, icons or taskbar in tiling.
- W5: I count 447 commits, 276 with plugins, services or flavors, 42 with core or API (without merges).
- W3 and W6 are as the draft says.
- xp and tiling have opposite models: true for list, order and placement. For a floating window under the pointer they are close, so direct sending fits both.
- `resized` and `pinned` equal xp's code today. The give order in 5.4 matches both looks.
- The rejected alternatives: I agree with all of them.

## 5. Blockers

1. F1 to F4 must be in the draft before step 3 is built.
2. The owner's word on dropping the stacking core (F6).

Daily driver: steps 1 and 2 are safe. Step 3 touches xp's working resize, so its commit needs xp's tour. Step 4 is the only real danger.

## 6. Contradictions the draft missed

- `RULES.md:53` and `PLAN.md:64` against section 7 (F6).
- Goal 2, "rebuild any workflow with little code" (`vision.md`), against "no shared window list, never". A third party who wants a stacking look gets the book, the focus and two functions. The vision must say so.
- `glossary.md:50` still lists a "stacking window manager" as a block.

## 7. The owner questions

1. **What the rule covers:** a. Moving folders fixes nothing.
2. **Side of the kit after 1.0:** a, but not worth asking now. Nothing before 1.0 depends on it. Correct the table and ask at the cut.
3. **Mouse resize:** a. Ask it as pure behaviour; "does geometry belong in the kit" is ours to answer.
4. **Panel and desktop:** a. Worth asking, because the plan promises both after 3 January.

**Missing:** *"The stacking core of the plan falls away; tiling and xp share only the resize arithmetic. Agreed?"* Ask it first. My answer: yes.

**Still too much for KISS?** Little. If the owner picks "no mouse resize", `frame` goes too.
