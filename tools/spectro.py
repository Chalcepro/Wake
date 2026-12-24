"""Spectrogram sheet: see sound instead of hearing it (Wake voice rounds).

    py -3.12 tools/spectro.py out.png "label=path.wav" "label=path.wav@1.2-2.0" ...

Each row: the sound's frequencies over time (dark = strong; 0-10 kHz, lines every 1 kHz) with its loudness on top.
Formants show as dark horizontal bands in vowels, hiss as fuzzy clouds high up, gaps as blank columns.
`@a-b` cuts seconds a to b. Every row uses the same time scale (pixels per second), so durations compare directly.
Only numpy + Pillow. Nothing is uploaded.
"""
import sys, wave
import numpy as np
from PIL import Image, ImageDraw

PX_PER_S, ROW_H, TOP_H, FMAX, LEFT = 600, 260, 40, 10000, 150


def load(spec):
    path, cut = (spec.split("@") + [None])[:2]
    w = wave.open(path)
    sr, ch = w.getframerate(), w.getnchannels()
    x = np.frombuffer(w.readframes(w.getnframes()), np.int16).astype(np.float32) / 32768
    x = x.reshape(-1, ch).mean(1)
    if cut:
        a, b = (float(v) for v in cut.split("-"))
        x = x[int(a * sr):int(b * sr)]
    return x, sr


def spectrogram(x, sr):
    hop, win = int(sr / PX_PER_S), int(sr * 0.012)           # 12 ms window: shows both pitch pulses and formants
    win = max(win, 64)
    w = np.hanning(win)
    frames = [x[i:i + win] * w for i in range(0, max(len(x) - win, 1), hop)]
    S = np.abs(np.fft.rfft(np.array(frames), n=2048, axis=1))
    f = np.fft.rfftfreq(2048, 1 / sr)
    S = S[:, f <= FMAX]
    db = 20 * np.log10(S + 1e-7)
    db = np.clip((db - (db.max() - 70)) / 70, 0, 1)            # 70 dB of range, loudest = 1
    loud = np.array([np.sqrt((x[i:i + win] ** 2).mean()) for i in range(0, max(len(x) - win, 1), hop)])
    return db, loud, f[f <= FMAX]


def colour(v):
    # white (silent) -> purple -> near-black (strong): easy to read on paper or a phone
    c0, c1, c2 = np.array([255, 255, 255.]), np.array([150, 90, 200.]), np.array([20, 10, 40.])
    v = v[..., None]
    return np.where(v < .5, c0 + (c1 - c0) * (v / .5), c1 + (c2 - c1) * ((v - .5) / .5)).astype(np.uint8)


def main():
    out, rows = sys.argv[1], sys.argv[2:]
    data = []
    for r in rows:
        label, spec = r.split("=", 1)
        x, sr = load(spec)
        data.append((label, x, sr, *spectrogram(x, sr)))
    width = LEFT + max(d[3].shape[0] for d in data) + 20
    img = Image.new("RGB", (width, len(data) * (ROW_H + TOP_H + 30) + 10), "white")
    dr = ImageDraw.Draw(img)
    y0 = 10
    for label, x, sr, db, loud, f in data:
        spec_img = colour(db.T[::-1])                          # time across, low frequencies at the bottom
        spec_img = Image.fromarray(spec_img).resize((db.shape[0], ROW_H), Image.BILINEAR)
        img.paste(spec_img, (LEFT, y0 + TOP_H))
        lmax = max(loud.max(), 1e-6)
        pts = [(LEFT + i, y0 + TOP_H - 2 - int((TOP_H - 6) * l / lmax)) for i, l in enumerate(loud)]
        if len(pts) > 1: dr.line(pts, fill=(200, 60, 40), width=2)
        for k in range(0, FMAX + 1, 1000):
            yy = y0 + TOP_H + ROW_H - int(ROW_H * k / FMAX)
            dr.line([(LEFT - 6, yy), (LEFT + db.shape[0], yy)], fill=(210, 210, 210) if k else (120, 120, 120))
            dr.text((LEFT - 48, yy - 6), f"{k // 1000}k", fill=(90, 90, 90))
        for s in np.arange(0, len(x) / sr, 0.1):
            xx = LEFT + int(s * PX_PER_S)
            dr.line([(xx, y0 + TOP_H + ROW_H), (xx, y0 + TOP_H + ROW_H + 5)], fill=(90, 90, 90))
        dr.text((8, y0 + TOP_H + 10), label, fill=(0, 0, 0))
        dr.text((8, y0 + TOP_H + 26), f"{len(x) / sr:.2f} s", fill=(90, 90, 90))
        dr.text((8, y0 + 8), "loudness", fill=(200, 60, 40))
        y0 += ROW_H + TOP_H + 30
    img.save(out)
    print("wrote", out)


if __name__ == "__main__":
    main()
