"""English fallback. Only bounded 8-bit raster buffers cross the private pipe."""
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parent


def lines(tsv, width, height):
    groups = {}
    for row in tsv.splitlines():
        fields = row.split("\t", 11)
        if len(fields) != 12 or fields[0] != "5":
            continue
        x, y, w, h = map(int, fields[6:10])
        text = fields[11].strip()
        if (0 <= x < x+w <= width and 0 <= y < y+h <= height
                and 0 < len(text) <= 96 and text.isprintable() and float(fields[10]) >= 55):
            groups.setdefault(tuple(fields[1:5]), []).append((x, y, x+w, y+h, text))
    return list(groups.values())


def recognize(api, image, width, height):
    try:
        api.SetImageBytes(image, width, height, 1, width)
        return lines(api.GetTSVText(0), width, height)
    finally:
        api.Clear()


def serve(api, stream, output):
    while header := stream.readline(32):
        if not header.endswith(b"\n"):
            return
        width, height = map(int, header.split())
        if not (1 <= width <= 4096 and 1 <= height <= 1024 and width*height <= 2097152):
            return
        image = stream.read(width*height)
        if len(image) != width*height:
            return
        result = recognize(api, image, width, height)
        reply = json.dumps(result, ensure_ascii=True, separators=(",", ":"))
        output.write((reply if len(reply) <= 65535 else "[]") + "\n")
        output.flush()
        del image, reply, result


if __name__ == "__main__":
    import tesserocr
    with tesserocr.PyTessBaseAPI(path=str(ROOT / "tessdata"), lang="eng",
                                  oem=tesserocr.OEM.LSTM_ONLY,
                                  psm=tesserocr.PSM.SPARSE_TEXT) as engine:
        serve(engine, sys.stdin.buffer, sys.stdout)
