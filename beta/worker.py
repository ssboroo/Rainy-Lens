"""Local text-only worker. No sockets and no history."""
from pathlib import Path
import sys
import re

PROTECTED = re.compile(r"[{}%<>@\\/]|https?:|\$|[\x00-\x1f]")
LATIN = re.compile(r"[a-zA-Z]")
CYRILLIC = re.compile(r"[А-Яа-яӨөҮүЁё]")


def allowed(text):
    return 2 <= len(text) <= 320 and LATIN.search(text) and not PROTECTED.search(text)


def accept(source, candidate):
    candidate = " ".join(candidate.split())
    return bool(
        candidate
        and CYRILLIC.search(candidate)
        and re.findall(r"\d+", candidate) == re.findall(r"\d+", source)
    )


def load(root):
    import ctranslate2
    import sentencepiece

    model = Path(root) / "translate-en_mn-1_0"
    processor = sentencepiece.SentencePieceProcessor(model_file=str(model / "sentencepiece.model"))
    engine = ctranslate2.Translator(
        str(model / "model"),
        device="cpu",
        compute_type="float32",
        inter_threads=1,
        intra_threads=2,
    )
    return processor, engine


def translate(processor, engine, text):
    if not allowed(text):
        return ""
    tokens = processor.encode(text, out_type=str)
    if len(tokens) > 160:
        return ""
    answer = engine.translate_batch([tokens], beam_size=2, max_decoding_length=200)[0]
    candidate = processor.decode(answer.hypotheses[0]).strip()
    return candidate if accept(text, candidate) else ""


def main():
    root = Path(sys.executable).parent if len(sys.argv) == 1 else Path(sys.argv[1])
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stdin.reconfigure(encoding="utf-8")
    try:
        processor, engine = load(root)
    except Exception as exc:
        print(f"AI worker failed to load: {exc}", file=sys.stderr, flush=True)
        raise SystemExit(1)
    for raw in sys.stdin:
        result = ""
        try:
            result = translate(processor, engine, raw.strip())
        except Exception:
            result = ""
        print(result, flush=True)


if __name__ == "__main__":
    main()
