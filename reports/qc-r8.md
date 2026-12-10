# qc-r8 handback

Command: `tools/size-ratchet && tools/sleep-ratchet && tools/lint-ratchet && cargo clippy --workspace --all-targets -- -D warnings`

- On 9c3c6408b: `ok: size-ratchet (0 files over 1500)`, `ok: sleep-ratchet (sleep 777, sleep-all 927)`,
  `ok: lint-ratchet (allow 356, no-reason 0, eprintln 17)`, clippy `Finished`. Sleep +1 against r7
  (776/926): tests/gate-construct-pull.sh:269, f89e56690 do-2, landed 9c3c6408b, with a ratchet-raise reason.
- Lane head: the same lines.
- Review: reports/qc.md "## r8" (qc8-1 to qc8-7).
- Fixes: qc8-3 red 996c8566e, fix 7e3b97571; qc8-4 ff401a462. Landed a83e9e4f2 on dev (gate green 1415 s).
- Open: qc8-1 MAJOR (give-key chord and walk routing in core place.rs:56); qc8-2, qc8-5, qc8-6 MINOR; qc8-7 COSMETIC.
