"""Bundle a local Windows build, license notices and component inventory."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import zipfile

exe=Path(sys.argv[1])
assert exe.read_bytes()[:2]==b'MZ'
metadata=json.loads(subprocess.check_output(['cargo','metadata','--locked','--format-version','1']))
out=Path('dist/Rainy-Lens-1.1.0-Core.zip')
with zipfile.ZipFile(out,'w',strict_timestamps=False,compression=zipfile.ZIP_DEFLATED) as z:
    z.write(exe,'rainy-lens.exe')
    z.write('dist/lexicon.sqlite3','lexicon.sqlite3')
    z.write('PREVIEW.md','START.txt')
    z.write('LICENSE')
    z.write('NOTICE')
    z.write('Cargo.lock')
    for f in Path('dictionaries/licenses').glob('*.txt'):
        z.write(f,'licenses/'+f.name)
    inventory=[]
    for p in metadata['packages']:
        name=p['name']+'-'+p['version']
        inventory.append({k:p[k] for k in ('name','version','license','repository')})
        for f in Path(p['manifest_path']).parent.iterdir():
            if f.is_file() and f.name.lower().startswith(('license','copying','notice')):
                z.write(f,'licenses/'+name+'/'+f.name)
    z.writestr('components.json',json.dumps(inventory,indent=2))
with zipfile.ZipFile(out) as z:
    assert z.testzip() is None
print(hashlib.sha256(out.read_bytes()).hexdigest(),out)
