# Long random runs, all looks
`python3 -u tests/soak.py LOOK --minutes N --seed N` (read its head; env as in `tests/fedora.sh env DEMO_SIZE=1920x1200 BIN=$b CHORA_BIN=$b python3 -u tests/soak.py ...`
with `b=$REPO/target/release`). Seeds 5001 upward, 40 minutes each, two at a time, every look at least four seeds, among them two screens and other sizes if
soak can (else say so). Then one run of three hours in tiling. For each red: replay the seed, cut it down to the fewest acts, find the cause.
Read `chora.log` and the logs of the looks after each run also when it is green: warnings that repeat, refused drawings, restarts, growth of files.
