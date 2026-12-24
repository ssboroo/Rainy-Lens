#!/usr/bin/env python3
"""Development-only collector. Requires polib. No runtime Python dependency."""
import argparse, json, pathlib, subprocess, tempfile, hashlib
import polib

p=argparse.ArgumentParser()
p.add_argument("manifest", type=pathlib.Path)
p.add_argument("--output", type=pathlib.Path, default=pathlib.Path("dictionaries/en-mn/collected.jsonl"))
a=p.parse_args()
rows={}
for src in json.loads(a.manifest.read_text(encoding="utf-8")):
    if not src.get("license_reviewed") or not src.get("revision"):
        print("Skipping unreviewed or unpinned source:",src["url"])
        continue
    with tempfile.TemporaryDirectory() as d:
        subprocess.run(["git","clone","--filter=blob:none","--no-checkout",src["url"],d],check=True)
        subprocess.run(["git","-C",d,"checkout","--detach",src["revision"]],check=True)
        revision=subprocess.check_output(["git","-C",d,"rev-parse","HEAD"],text=True).strip()
        for f in pathlib.Path(d).glob(src["glob"]):
            for e in polib.pofile(str(f)):
                if e.obsolete or "fuzzy" in e.flags or e.msgid_plural or not e.msgid.strip() or not e.msgstr.strip() or e.msgid==e.msgstr:
                    continue
                key=(e.msgid,e.msgstr,src["domain"],e.msgctxt or "")
                rows.setdefault(key,{"source":e.msgid,"target":e.msgstr,"domain":src["domain"],"context":e.msgctxt or "","source_lang":"en","target_lang":"mn","status":"draft","license":src["license"],"provenance":src["url"],"revision":revision,"path":str(f.relative_to(d))})
a.output.parent.mkdir(parents=True,exist_ok=True)
with a.output.open("w",encoding="utf-8") as out:
    for key in sorted(rows):
        out.write(json.dumps(rows[key],ensure_ascii=False)+"\n")
print("Unique contextual pairs:",len(rows))
print("SHA256:",hashlib.sha256(a.output.read_bytes()).hexdigest())
