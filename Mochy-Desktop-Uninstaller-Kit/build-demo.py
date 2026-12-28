"""Generate a self-contained demo from the modular UI. No network or dependencies."""
from pathlib import Path
import re,json,base64,mimetypes
root=Path(__file__).parent
def data(name):
 f=root/name
 return 'data:'+(mimetypes.guess_type(f.name)[0] or 'application/octet-stream')+';base64,'+base64.b64encode(f.read_bytes()).decode('ascii')
html=(root/'index.html').read_text()
css=(root/'styles.css').read_text()
for p in ['assets/fonts/inter-400Regular.woff','assets/fonts/inter-700Bold.woff','assets/fonts/kr.woff','assets/fonts/kr-bold.woff','assets/poster.png']:
 css=css.replace(p,data(p))
html=html.replace('<link rel="stylesheet" href="styles.css">','<style>'+css+'</style>')
for p in ['assets/logo.png','assets/poster.png']:html=html.replace(p,data(p))
files=['locale.mjs','messages.mjs','session.mjs','adapter-demo.mjs','adapter-host.mjs','ui.mjs']
parts=[]
for f in files:
 s=(root/'src'/f).read_text()
 s=re.sub(r'^import .*?;\s*$', '', s, flags=re.M)
 s=re.sub(r'^export\s+', '', s, flags=re.M)
 parts.append('// '+f+'\n'+s)
media={p.name:data('assets/mascot/'+p.name) for p in (root/'assets/mascot').glob('*.mp4')}
script='globalThis.MOCHY_UNINSTALL_MEDIA='+json.dumps(media)+';\n'+'\n'.join(parts)
# Local HTML is explicitly demo only. The modular index is the host integration entry point.
script=script.replace('const mode=query.get("mode")==="host"||globalThis.mochyUninstallerBridge!=null?"host":"demo";','const mode="demo";')
html=html.replace('<script type="module" src="src/ui.mjs"></script>','<script type="module">'+script+'</script>')
license=(root/'assets/fonts/OFL-Inter.txt').read_text().replace('--','—')
html=html.replace('</head>','<!-- Embedded Inter and Noto Sans CJK KR subsets. Noto Sans CJK © 2014–2021 Adobe. SIL OFL 1.1.\n'+license+'\n-->\n</head>')
(root/'demo.html').write_text(html)
print(root/'demo.html')
