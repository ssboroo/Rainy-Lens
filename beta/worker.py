"""Local text-only worker. No sockets and no history."""
from pathlib import Path
import sys
import re
import ctranslate2
import sentencepiece

root = Path(sys.executable).parent if len(sys.argv)==1 else Path(sys.argv[1])
model = root/'translate-en_mn-1_0'
sp = sentencepiece.SentencePieceProcessor(model_file=str(model/'sentencepiece.model'))
engine = ctranslate2.Translator(str(model/'model'),device='cpu',compute_type='float32',
                               inter_threads=1,intra_threads=2)
sys.stdout.reconfigure(encoding='utf-8')
sys.stdin.reconfigure(encoding='utf-8')
for raw in sys.stdin:
    s=raw.strip()
    result=''
    if 2<=len(s)<=320 and re.search('[a-zA-Z]',s) and not re.search(r'[{}%<>@\\/]|https?:|\$|[\x00-\x1f]',s):
        tokens=sp.encode(s,out_type=str)
        if len(tokens)<=160:
            answer=engine.translate_batch([tokens],beam_size=2,max_decoding_length=200)[0]
            candidate=sp.decode(answer.hypotheses[0]).strip()
            if (re.search('[А-Яа-яӨөҮүЁё]',candidate) and
                re.findall(r'\d+',candidate)==re.findall(r'\d+',s)):
                result=' '.join(candidate.split())
    print(result,flush=True)
