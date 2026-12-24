"""Build a local, replaceable SQLite pack from validated en-mn JSONL."""
import argparse
import os
import pathlib
import sqlite3
import tempfile
from merge_lexicon import ROOT, read_rows, placeholders, key

def build(source, output, drafts=False):
    output.parent.mkdir(parents=True, exist_ok=True)
    fd, tmp = tempfile.mkstemp(dir=output.parent)
    os.close(fd)
    db = sqlite3.connect(tmp)
    seen = set()
    try:
        db.executescript("""
            PRAGMA application_id=1380730195;
            PRAGMA user_version=1;
            CREATE TABLE terms(
              phrase TEXT, domain TEXT, context TEXT, translation TEXT NOT NULL,
              draft INTEGER NOT NULL CHECK(draft IN(0,1)),
              PRIMARY KEY(phrase,domain,context)
            ) WITHOUT ROWID;
        """)
        with db:
            for path in sorted(source.glob('*.jsonl')):
                for n, row in enumerate(read_rows(path), 1):
                    s, t = row['source'], row['target']
                    draft = row.get('status') == 'draft'
                    if not draft and row.get('status') != 'reviewed':
                        raise ValueError(f'{path}:{n} unknown review state')
                    if draft and not drafts:
                        continue
                    if not row.get('provenance') or any(ord(c)<32 for c in s+t) or placeholders(s)!=placeholders(t):
                        raise ValueError(f'{path}:{n} invalid provenance, controls or tokens')
                    k = key(row)
                    if k in seen:
                        raise ValueError(f'{path}:{n} duplicate')
                    seen.add(k)
                    phrase = ' '.join(s.split()).translate(str.maketrans('ABCDEFGHIJKLMNOPQRSTUVWXYZ','abcdefghijklmnopqrstuvwxyz'))
                    db.execute('INSERT INTO terms VALUES (?,?,?,?,?)',(phrase,k[1],k[2],t,draft))
        if not seen or db.execute('PRAGMA integrity_check').fetchone()!=('ok',):
            raise ValueError('No eligible entries or invalid database. Use --drafts only for preview.')
        db.close()
        os.replace(tmp, output)
        return len(seen)
    finally:
        db.close()
        pathlib.Path(tmp).unlink(missing_ok=True)

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--drafts',action='store_true')
    p.add_argument('--output',type=pathlib.Path,default=ROOT/'dist/lexicon.sqlite3')
    args=p.parse_args()
    print(build(ROOT/'dictionaries/en-mn',args.output,args.drafts),'entries')
