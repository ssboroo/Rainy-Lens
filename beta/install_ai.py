"""Optional per-user offline model installation. Never downloads during translation."""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import urllib.request
from safezip import safe_extract

def fetch(asset, path):
    for attempt in range(3):
        try:
            print("Downloading",asset["name"],flush=True)
            with urllib.request.urlopen(asset["url"],timeout=120) as src, path.open("wb") as out:
                shutil.copyfileobj(src,out)
            with path.open("rb") as f:
                if hashlib.file_digest(f,'sha256').hexdigest()!=asset["sha256"]:
                    raise ValueError("Unexpected file digest")
            return
        except OSError:
            if attempt==2:
                raise

def install(base):
    destination=base/'ai'
    if destination.exists():
        print('AI pack already installed. Checking it now.')
        check(base,destination)
        return
    assets=json.loads((base/'assets.json').read_text(encoding='utf8'))
    with tempfile.TemporaryDirectory(dir=base) as tmp:
        temp=Path(tmp)
        stage=temp/'runtime'
        shutil.copytree(base/'runtime',stage)
        for asset in assets[1:]:
            path=temp/'asset.zip'
            fetch(asset,path)
            safe_extract(path, stage)
            path.unlink()
        check(base,stage)
        stage.rename(destination)

def check(base,root):
    p=subprocess.run([str(root/'python.exe'),'-I','-u',str(base/'worker.py')],
                     input=b'Please select a folder.\n',stdout=subprocess.PIPE,timeout=90,check=True)
    if not any(c in 'АБВГДЕЁЖЗИЙКЛМНОӨПРСТУҮФХЦЧШЩЪЫЬЭЮЯабвгдеёжзийклмноөпрстуүфхцчшщъыьэюя' for c in p.stdout.decode('utf8')):
        raise ValueError("AI translation self-test failed")

if __name__=='__main__':
    try:
        install(Path(__file__).resolve().parent)
        print('AI ready. Return to Rainy Lens.')
    except Exception as exc:
        print('AI setup failed:',exc)
        print('Check the network, disk space and Microsoft Visual C++ x64 runtime.')
        input('Press Enter to close.')
        raise SystemExit(1)
