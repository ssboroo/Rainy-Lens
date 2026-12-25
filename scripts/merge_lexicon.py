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
    parser.add_argument("--max-new", type=int, default=TARGET, help="Maximum accepted entries in this run")
    parser.add_argument("--batch-size", type=int, default=2500, help="Maximum entries per output JSONL file")
    args = parser.parse_args()
    if not 1 <= args.batch_size <= TARGET:
        parser.error("--batch-size must be between 1 and 300000")
    if not 0 <= args.max_new <= TARGET:
        parser.error("--max-new must be between 0 and 300000")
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
            if len(existing) >= TARGET or len(added) >= args.max_new:
                break
            if row.get("domain") == "reference" and normalize(row["source"]) in sources:
                duplicates += 1
                continue
            if not all(row.get(f) for f in ("license", "provenance", "revision", "path")):
                rejected += 1
                continue
            if (any(ord(c) < 32 for c in row["source"] + row["target"])
                    or placeholders(row["source"]) != placeholders(row["target"])):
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
    for offset in range(0, len(added) if args.write else 0, args.batch_size):
        index = 1
        while (args.directory / f"import-{index:05d}.jsonl").exists():
            index += 1
        destination = args.directory / f"import-{index:05d}.jsonl"
        with destination.open("x", encoding="utf-8") as stream:
            for row in added[offset:offset+args.batch_size]:
                stream.write(json.dumps(row, ensure_ascii=False) + "\n")
    reviewed = sum(r.get("status") == "reviewed" for r in existing.values())
    by_domain = {}
    for row in existing.values():
        by_domain[row["domain"]] = by_domain.get(row["domain"], 0) + 1
    print(json.dumps({"reviewed": reviewed, "draft": sum(r.get("status") == "draft" for r in existing.values()),
        "reference": by_domain.get("reference", 0),
        "non_reference": len(existing) - by_domain.get("reference", 0),
        "existing_unique": before, "new_unique": len(added),
        "total_unique": len(existing), "target": TARGET,
        "remaining": max(0, TARGET-len(existing)), "duplicates": duplicates,
        "conflicts": conflicts, "rejected": rejected,
        "batch_size": args.batch_size, "batches": (len(added)+args.batch_size-1)//args.batch_size,
        "written": bool(args.write and added)}, indent=2))

if __name__ == "__main__":
    main()
