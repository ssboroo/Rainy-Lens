"""English fallback. Only bounded 8-bit raster buffers cross the private pipe."""
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parent

# A small second line next to a drop-down arrow can score poorly even if
# spelled exactly right. Require a reliable first line in the same column.
WRAPPED = {
    "used": "recently", "trig": "math", "time": "date", "reference": "lookup",
    "function": "insert", "functions": "more", "manager": "name",
    "options": "calculation", "window": "watch",
}


def lines(tsv, width, height):
    groups = {}
    anchors = {}
    uncertain = []
    for row in tsv.splitlines():
        fields = row.split("\t", 11)
        if len(fields) != 12 or fields[0] != "5":
            continue
        x, y, w, h = map(int, fields[6:10])
        text = fields[11].strip()
        if not (0 <= x < x+w <= width and 0 <= y < y+h <= height
                and 0 < len(text) <= 96 and text.isprintable()):
            continue
        confidence = float(fields[10])
        word = (x, y, x+w, y+h, text)
        key = text.casefold()
        if confidence >= 55:
            groups.setdefault(tuple(fields[1:5]), []).append(word)
            if key in WRAPPED.values():
                anchors.setdefault(key, []).append(word)
        elif confidence >= 15 and key in WRAPPED:
            uncertain.append((WRAPPED[key], word))
    result = list(groups.values())
    for prefix, word in uncertain:
        x, y, right, bottom, _ = word
        for left, top, end, base, _ in anchors.get(prefix, ()):
            height_px = max(bottom - y, base - top)
            if (0 <= y - base <= height_px and x < end and right > left
                    and abs(x + right - left - end) <= 2 * height_px):
                result.append([word])
                break
    return result


# Dark buttons on a light toolbar are easy to miss in sparse text mode.
# Keep coordinates unchanged and use only the existing OCR pass.
DARK_RUN = re.compile(rb'[\x90-\xff]([\x00-\x7f]{40,280})(?=[\x90-\xff])')
INVERSE = bytes(255 if value < 160 else 0 for value in range(256))


def toolbar_contrast(image, width, height):
    if width < 80 or height < 18:
        return image
    result = None
    # Bound the search to a narrow band. Require light pixels on all four
    # sides, dark edges, and contrasting ink inside a short rectangle.
    for y in range(2, min(height-15, 180), 2):
        for match in DARK_RUN.finditer(image, y*width, (y+1)*width):
            start, stop = match.span(1)
            left, right = start - y*width, stop - y*width
            if image[start-2*width+5] < 144:
                continue
            top = y - int(image[start-width+5] < 144)
            edge = (top+5)*width
            # Rounded corners can make the first scanline slightly narrower.
            lo, hi = max(0, left-4), min(width, right+4)
            while left > lo and image[edge+left-1] < 144:
                left -= 1
            while right < hi and image[edge+right] < 144:
                right += 1
            bottom = y
            while bottom < min(height, top+80):
                base = bottom*width
                if max(image[base+left+3], image[base+right-4]) >= 144:
                    break
                bottom += 1
            if not 16 <= bottom-top < min(80, right-left) or bottom >= height:
                continue
            if image[bottom*width+(left+right)//2] < 144:
                continue
            last, mid = (bottom-2)*width, ((top+bottom)//2)*width
            if (max(image[last+left+4:last+right-4]) > 150
                    or max(image[mid+left:mid+right]) < 185):
                continue
            if result is None:
                result = bytearray(image)
            for offset in range(top*width, bottom*width, width):
                lo, hi = offset+left, offset+right
                result[lo:hi] = image[lo:hi].translate(INVERSE)
    return image if result is None else bytes(result)


def recognize(api, image, width, height):
    try:
        image = toolbar_contrast(image, width, height)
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
