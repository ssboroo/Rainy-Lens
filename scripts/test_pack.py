import json
import pathlib
import sqlite3
import tempfile
import unittest
from build_pack import build

class Pack(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = pathlib.Path(tmp.name)
        self.pack = self.root/'db'
        self.row = dict(source='Save {name}',target='{name} хадгалах',source_lang='en',
                        target_lang='mn',status='reviewed',domain='general',provenance='fixture')

    def write(self,*rows):
        (self.root/'data.jsonl').write_text(''.join(json.dumps(r)+'\n' for r in rows),encoding='utf8')

    def test_no_drafts_by_default(self):
        self.write(dict(self.row,status='draft'))
        with self.assertRaises(ValueError):
            build(self.root,self.pack)
        self.assertFalse(self.pack.exists())
        self.assertEqual(build(self.root,self.pack,True),1)

    def test_failed_rebuild_preserves_old_pack(self):
        self.write(self.row)
        build(self.root,self.pack)
        old=self.pack.read_bytes()
        for change in [dict(target='алдаа'),dict(target_lang='ru'),dict(status='other'),
                       dict(provenance=''),dict(source='SAVE  {name}')]:
            self.write(self.row,dict(self.row,**change))
            with self.assertRaises(ValueError):
                build(self.root,self.pack)
            self.assertEqual(self.pack.read_bytes(),old)

    def test_context(self):
        self.write(self.row,dict(self.row,domain='office'))
        self.assertEqual(build(self.root,self.pack),2)
        db=sqlite3.connect(self.pack)
        self.addCleanup(db.close)
        self.assertEqual(db.execute('SELECT DISTINCT phrase FROM terms').fetchall(),[('save {name}',)])
