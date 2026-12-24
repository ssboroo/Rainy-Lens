"""Stage the portable core and the private Python runtime for NSIS."""
import json
import sys
from pathlib import Path
from zipfile import ZipFile
import subprocess
import tempfile
import shutil
from install_ai import fetch

subprocess.run([sys.executable,'scripts/package_preview.py',sys.argv[1]],check=True)
stage=Path('dist/stage')
if stage.exists():
    shutil.rmtree(stage)
with ZipFile('dist/Rainy-Lens-0.2-Core.zip') as core:
    core.extractall(stage)
asset=json.loads(Path('beta/assets.json').read_text())[0]
with tempfile.TemporaryDirectory() as tmp:
    archive=Path(tmp)/'py.zip'
    if len(sys.argv)>2:
        import hashlib
        shutil.copyfile(sys.argv[2],archive)
        if hashlib.sha256(archive.read_bytes()).hexdigest()!=asset['sha256']:
            raise ValueError('Wrong runtime')
    else:
        fetch(asset,archive)
    with ZipFile(archive) as f:
        f.extractall(stage/'runtime')
