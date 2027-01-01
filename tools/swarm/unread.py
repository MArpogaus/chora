"""Lists for each commit of a range the lines that never stood in a tool result of the transcripts.
Usage: python3 -I unread.py RANGE; the lines go to /tmp/xr/unread.json. Status 1 when there are any."""
import json,re,subprocess,sys,pathlib
rng=sys.argv[1]; repo='/home/user/wt/fix'
seen=set()
norm=lambda s:re.sub(r'\s+',' ',s).strip()
strip=re.compile(r'^(\s*\d+[\t→:|-])?\s*([+-]{1,2})?')
def add(t):
    for l in t.split('\n'):
        seen.add(norm(l)); seen.add(norm(l[1:])); seen.add(norm(re.sub(r'^\s*[+\- ]{1,2}','',l))); seen.add(norm(re.sub(r'^\s*\d+[\t→:|-]','',l))); seen.add(norm(re.sub(r'^[^\s:]+[:-]\d+[:-]','',l)))
def walk(c):
    if isinstance(c,str): add(c)
    elif isinstance(c,list):
        for x in c: walk(x)
    elif isinstance(c,dict):
        if c.get('type')=='text': add(c['text'])
        elif 'content' in c: walk(c['content'])
root=pathlib.Path('/root/.claude/projects/-home-user')
for f in root.glob('*.jsonl'):
    for line in open(f,errors='replace'):
        try: m=json.loads(line)
        except ValueError: continue
        c=(m.get('message') or {}).get('content')
        if isinstance(c,list):
            for x in c:
                if isinstance(x,dict) and x.get('type')=='tool_result': walk(x.get('content'))
                if isinstance(x,dict) and x.get('type')=='tool_use':
                    for v in (x.get('input') or {}).values():
                        if isinstance(v,str): add(v)
print('lines known',len(seen),file=sys.stderr)
run=lambda *a:subprocess.run(['git','-C',repo,*a],capture_output=True,text=True,errors='replace').stdout
tot=0; out=[]
for h in run('log','--no-merges','--format=%h',rng).split():
    file=None; miss={}; n=0
    for l in run('show','--format=','--no-color','-U0',h).split('\n'):
        if l.startswith('+++ ') or l.startswith('--- '):
            if l[4:]!='/dev/null': file=l[6:]
            continue
        if l[:1] in '+-' and l and len(norm(l[1:]))>6:
            n+=1
            if norm(l[1:]) not in seen: miss.setdefault(file,[]).append(l)
    k=sum(map(len,miss.values()))
    if k: out.append((h,k,n,miss)); tot+=k
json.dump([(h,k,n,m) for h,k,n,m in out],open('/tmp/xr/unread.json','w'))
print(len(out),'commits with unseen lines,',tot,'lines')
for h,k,n,m in sorted(out,key=lambda r:-r[1]):
    print(h,f'{k}/{n}',run('log','-1','--format=%ad %s','--date=format:%d.%H:%M',h).strip()[:80],{f.split('/')[-1]:len(v) for f,v in list(m.items())[:5]})
sys.exit(1 if tot else 0)
