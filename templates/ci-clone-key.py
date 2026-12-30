#!/usr/bin/env python3
"""Give one repository its own read-only clone key: GitHub deploy key + Woodpecker secret `clone_ssh_key`.
Prints names and fingerprints only, never the private key. --public-only: do not add the key to GitHub, print the public part."""
import json,subprocess,sys,pathlib,tempfile
repo=sys.argv[1]; public_only='--public-only' in sys.argv
tok=pathlib.Path.home().joinpath('.config/cori/woodpecker-token').read_text().strip()
TITLE='woodpecker-clone (read-only)'
def wp(method,path,body=None):
    with tempfile.TemporaryDirectory() as t:
        cfg=f'header = "Authorization: Bearer {tok}"\nheader = "Content-Type: application/json"\n'
        if body is not None:
            cfg+='data = '+json.dumps(json.dumps(body))+'\n'
        o=subprocess.run(['curl','-sS','--max-time','30','-w','\n%{http_code}','-X',method,'-K','-','https://ci.maszlanka.pl/api'+path],input=cfg.encode(),capture_output=True)
    txt,code=o.stdout.decode().rsplit('\n',1); return int(code),txt
c,t=wp('GET','/repos/lookup/'+repo); assert c==200,(c,'lookup'); rid=json.loads(t)['id']
c,t=wp('GET',f'/repos/{rid}/secrets?perPage=50'); assert c==200
if any(s['name']=='clone_ssh_key' for s in json.loads(t) or []): sys.exit(f'{repo}: secret clone_ssh_key already exists, nothing changed')
with tempfile.TemporaryDirectory() as d:
    k=pathlib.Path(d)/'k'
    subprocess.run(['ssh-keygen','-q','-t','ed25519','-N','','-C','woodpecker-clone:'+repo,'-f',str(k)],check=True)
    priv=k.read_text(); pub=(k.parent/'k.pub').read_text().strip()
    fp=subprocess.run(['ssh-keygen','-lf',str(k)+'.pub'],capture_output=True,text=True).stdout.split()[1]
c,t=wp('POST',f'/repos/{rid}/secrets',{'name':'clone_ssh_key','value':priv,'events':['push','pull_request','manual','cron','tag','release','deployment'],'images':['docker.io/woodpeckerci/plugin-git']})
assert c in(200,201),(c,'secret not saved')
print(repo,'woodpecker secret ok, length',len(priv),'fingerprint',fp)
if public_only: print('PUBLIC KEY:',pub)
else:
    o=subprocess.run(['gh','api','-X','POST',f'repos/{repo}/keys','--input','-','--jq','"deploy key id \\(.id) read_only=\\(.read_only)"'],input=json.dumps({'title':TITLE,'key':pub,'read_only':True}),capture_output=True,text=True)
    print(o.stdout.strip() or o.stderr[-200:])
