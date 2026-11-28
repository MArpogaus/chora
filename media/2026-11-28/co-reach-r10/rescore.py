import re,sys
# re-score a hand10 log with the r10 criterion: told, foot on VIRTUAL-1 shown, mode use, after-key bar Pull out or Super Alt 4 Put back (co-80b)
for f in sys.argv[1:]:
    runs=re.split(r'(?m)^run \d+ in the pane:', open(f).read())[1:]
    ok=0
    for r in runs:
        b2=re.findall(r'after Super\+Alt\+2:.*?bar \[(.*?)\]', r, re.S)
        told='told: yes' in r; foot='foot on xp: VIRTUAL-1 True, mode use' in r
        ok+= bool(told and foot and b2 and ('Pull out' in b2[0] or 'Super Alt 4 Put back' in b2[0]))
    print(f.rsplit('/',1)[1], f"{ok}/{len(runs)}")
