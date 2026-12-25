import json
import pathlib
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import wikidata_mn as wd

def row(n):
    return dict(source=f"Fixture {n}", target=f"Туршилт {n}", domain="interface",
                source_lang="en", target_lang="mn", license="CC0-1.0",
                provenance="synthetic test", revision="1", path=str(n), status="draft")

class Batch(unittest.TestCase):
    def test_merge_cap_duplicates_provenance_placeholder_and_recount(self):
        with tempfile.TemporaryDirectory() as d:
            root = pathlib.Path(d)
            directory = root/"dict"
            directory.mkdir()
            def write(path, rows):
                path.write_text("".join(json.dumps(r)+"\n" for r in rows))
            write(directory/"existing.jsonl", [row(0)])
            file = root/"input.jsonl"
            write(file, [row(0), dict(row(1), license=""), dict(row(2),source="File {name}")] +
                  [row(i) for i in range(3, 130)])
            cmd = [sys.executable, str(wd.ROOT/"scripts/merge_lexicon.py"), str(file),
                   "--directory", str(directory), "--max-new", "100", "--write"]
            first = json.loads(subprocess.check_output(cmd))
            self.assertEqual((first["new_unique"], first["total_unique"], first["duplicates"], first["rejected"]), (100,101,1,2))
            second = json.loads(subprocess.check_output(cmd))
            self.assertEqual((second["new_unique"], second["total_unique"]), (27,128))
            self.assertEqual(second["reviewed"],0)
            self.assertEqual(json.loads(subprocess.check_output(cmd))["new_unique"],0)

    def test_pagination_dedup_limit_restart(self):
        calls = []
        def page(cursor, limit):
            calls.append((cursor,limit))
            start = int(cursor["gapcontinue"]) if cursor else 0
            return [f"Q{i+1}" for i in range(start,start+limit)], {"gapcontinue":str(start+limit)}
        def labels(ids):
            return [dict(source=i, target="Туршилт") for i in ids]
        with patch.object(wd,"source_page",side_effect=page), patch.object(wd,"entity_rows",side_effect=labels):
            first, state, count = wd.collect({"q1"}, {}, 100, 10)
            self.assertEqual((len(first),count),(100,3))
            self.assertEqual(calls,[(None,50),({"gapcontinue":"50"},50),({"gapcontinue":"100"},1)])
            second, _, _ = wd.collect({"q1", *(wd.normalize(r["source"]) for r in first)},state,100,10)
            self.assertEqual(len(second),100)
            self.assertTrue(set(r["source"] for r in first).isdisjoint(r["source"] for r in second))

    def test_zero_new_still_advances_and_exhaustion_stops(self):
        with patch.object(wd,"source_page",return_value=(["Q1"],None)),patch.object(wd,"entity_rows",return_value=[]):
            rows,state,count=wd.collect(set(),{},100,10)
            self.assertEqual(rows,[])
            self.assertEqual(count,1)
            self.assertTrue(state["complete"])
            self.assertEqual(wd.collect(set(),state,100,10),([],state,0))

    def test_pinned_reference_only(self):
        with patch.object(wd,"request",return_value={"entities":{"Q1":{"lastrevid":42,"labels":{
            "en":{"value":"Save"}, "mn":{"value":"Хадгалах"}}},"Q2":{"labels":{
            "en":{"value":"Open"}, "mn":{"value":"Нээх"}}}}}):
            rows=wd.entity_rows(["Q1","Q2"])
            self.assertEqual(len(rows),1)
            self.assertEqual(rows[0]["revision"],"42")
            self.assertEqual(rows[0]["domain"],"reference")
            self.assertEqual(rows[0]["license"],"CC0-1.0")

    def test_failure_keeps_input_state(self):
        state={"continuation":{"gapcontinue":"A"},"complete":False}
        with patch.object(wd,"source_page",side_effect=[(["Q1"],{"gapcontinue":"B"}),ValueError("malformed")]),patch.object(wd,"entity_rows",return_value=[]):
            with self.assertRaises(ValueError):
                wd.collect(set(),state,100,10)
        self.assertEqual(state["continuation"],{"gapcontinue":"A"})

if __name__ == "__main__":
    unittest.main()
