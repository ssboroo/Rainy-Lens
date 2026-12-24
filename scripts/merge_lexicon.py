"""Merge reviewed-source JSONL imports without overwriting existing entries."""
import argparse
import json
import pathlib
import re
import unicodedata
import os

ROOT = pathlib.Path(__file__).resolve().parents[1]
TARGET = 300_000

def normalize(value):
    return " ".join(unicodedata.normalize("NFKC", value).casefold().split())

def key(row):
    return (normalize(row["source"]), normalize(row["domain"]),
            normalize(row.get("context", "")))

def read_rows(path):
    with path.open(encoding="utf-8") as stream:
        for number, line in enumerate(stream, 1):
            if not line.strip():
                continue
            row = json.loads(line)
            for field in ("source", "target", "domain"):
                if not isinstance(row.get(field), str) or not row[field].strip():
                    raise ValueError(f"{path}:{number}: invalid {field}")
            if row.get("source_lang") != "en" or row.get("target_lang") != "mn":
                raise ValueError(f"{path}:{number}: wrong language pair")
            yield row

def placeholders(s):
    return sorted(re.findall(r"\{[^{}]+\}|%\([^)]+\)[a-zA-Z]|%(?:\d+\$)?[sdif]|%\d+|\$\{[^{}]+\}", s))

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("imports", nargs="*", type=pathlib.Path)
    parser.add_argument("--directory", type=pathlib.Path, default=ROOT / "dictionaries/en-mn")
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    existing = {}
    duplicates = conflicts = rejected = 0
    for path in sorted(args.directory.glob("*.jsonl")):
        for row in read_rows(path):
            k = key(row)
            if k in existing:
                duplicates += 1
                conflicts += existing[k]["target"] != row["target"]
            else:
                existing[k] = row
    before = len(existing)
    sources = {k[0] for k in existing}
    added = []
    for path in args.imports:
        for row in read_rows(path):
            if len(existing) >= TARGET:
                break
            if row.get("domain") == "reference" and normalize(row["source"]) in sources:
                duplicates += 1
                continue
            if not all(row.get(f) for f in ("license", "provenance", "revision", "path")):
                rejected += 1
                continue
            if placeholders(row["source"]) != placeholders(row["target"]):
                rejected += 1
                continue
            k = key(row)
            if k in existing:
                duplicates += 1
                conflicts += existing[k]["target"] != row["target"]
                continue
            row["status"] = "draft"
            existing[k] = row
            added.append(row)
            sources.add(k[0])
    if args.write and added:
        args.directory.mkdir(parents=True, exist_ok=True)
    for offset in range(0, len(added) if args.write else 0, 2500):
        index = 1
        while (args.directory / f"import-{index:05d}.jsonl").exists():
            index += 1
        destination = args.directory / f"import-{index:05d}.jsonl"
        with destination.open("x", encoding="utf-8") as stream:
            for row in added[offset:offset+2500]:
                stream.write(json.dumps(row, ensure_ascii=False) + "\n")
    print(json.dumps({"existing_unique": before, "new_unique": len(added),
        "total_unique": len(existing), "target": TARGET,
        "remaining": max(0, TARGET-len(existing)), "duplicates": duplicates,
        "conflicts": conflicts, "rejected": rejected,
        "written": bool(args.write and added)}, indent=2))

if __name__ == "__main__":
    main()
