"""Collect CC0 concept labels from Wikidata. Keep them separate from UI overrides."""
import json, re, urllib.parse, urllib.request
from merge_lexicon import normalize

def fetch():
    query = """SELECT ?item ?en ?mn WHERE {
      ?article schema:about ?item ; schema:isPartOf <https://mn.wikipedia.org/> .
      ?item rdfs:label ?mn . FILTER(LANG(?mn)="mn")
      ?item rdfs:label ?en . FILTER(LANG(?en)="en")
    } LIMIT 300000"""
    url = "https://query.wikidata.org/sparql?" + urllib.parse.urlencode(dict(format="json",query=query))
    req = urllib.request.Request(url,headers={"User-Agent":"RainyLensLexicon/1.0 (https://github.com/ssboroo/Rainy-Lens)", "Accept":"application/sparql-results+json"})
    with urllib.request.urlopen(req, timeout=100) as response:
        return json.load(response)["results"]["bindings"]

def collect(results, revision):
    terms = {}
    for binding in results:
        qid, en, mn = (binding[k]["value"].strip().split("/")[-1] if k=="item" else binding[k]["value"].strip() for k in ("item","en","mn"))
        if not re.fullmatch(r"Q[1-9]\d*", qid):
            continue
        if not re.fullmatch(r"[A-Za-z][A-Za-z '’\-]{1,79}",en) or not re.fullmatch(r"[А-Яа-яЁёӨөҮү][А-Яа-яЁёӨөҮү '’\-]{1,79}",mn):
            continue
        k = normalize(en)
        if k in terms:
            if terms[k] and normalize(terms[k]["target"]) != normalize(mn):
                terms[k] = None
            continue
        terms[k] = dict(source=en,target=mn,source_lang="en",target_lang="mn",domain="reference",
                        license="CC0-1.0",provenance="https://www.wikidata.org/wiki/"+qid,
                        path=qid,revision=revision,status="draft")
    for k in sorted(terms):
        if terms[k]:
            yield terms[k]

if __name__=="__main__":
    import hashlib
    results=fetch()
    snapshot=hashlib.sha256(json.dumps(results,sort_keys=True).encode()).hexdigest()
    for row in collect(results,"snapshot-sha256:"+snapshot):
        print(json.dumps(row,ensure_ascii=False))
