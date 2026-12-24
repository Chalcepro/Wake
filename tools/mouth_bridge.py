"""Wake's rule voice as a CARRIER for a learned mouth (2026-12-24 experiment).

Wake decides who speaks and how (pitch, size, quirks, mood, timing) by rules. The learned mouth from the Formant repo
(trained on real men's voices) re-says the same thing the way a real throat would. Each Wake person gets a made-up
blend of the mouth's speakers, picked from a seed, so nobody real is copied.
    py -3.12 tools/mouth_bridge.py out.wav seed in1.wav [in2.wav ...]
"""
import os, sys, wave, importlib.util
import numpy as np, torch

FORMANT = os.path.join(os.path.dirname(__file__), "..", "..", "Formant")
k = torch.load(os.path.join(FORMANT, "mouth21", "mouth.pt"), map_location="cpu")
spec = importlib.util.spec_from_file_location("m", os.path.join(FORMANT, "cloud", "train_mouth2.py"))
T = importlib.util.module_from_spec(spec); spec.loader.exec_module(T)
m = T.Mouth(len(k["speakers"])); m.load_state_dict(k["state"]); m.eval()

def load(p):
    w = wave.open(p); sr = w.getframerate()
    x = np.frombuffer(w.readframes(w.getnframes()), np.int16).astype(np.float32).reshape(-1, w.getnchannels()).mean(1) / 32768
    n = int(len(x) * T.SR / sr)
    return np.interp(np.linspace(0, len(x) - 1, n), np.arange(len(x)), x).astype(np.float32)

out, seed, ins = sys.argv[1], int(sys.argv[2]), sys.argv[3:]
r = np.random.default_rng(seed)
w = torch.tensor(r.dirichlet(np.ones(len(k["speakers"])) * 0.5), dtype=torch.float32)   # this person's own blend
who = (w[:, None] * m.spk.weight).sum(0, keepdim=True)
all_ = []
with torch.no_grad():
    for p in ins:
        y = m(T.features(torch.from_numpy(load(p)[None])), who, seed=1)[0].numpy()
        all_ += [y / (np.abs(y).max() + 1e-9) * .85, np.zeros(T.SR // 2, np.float32)]
y = (np.concatenate(all_) * 32767).astype(np.int16)
with wave.open(out, "wb") as f:
    f.setnchannels(1); f.setsampwidth(2); f.setframerate(T.SR); f.writeframes(y.tobytes())
print("wrote", out, f"{len(y) / T.SR:.1f}s", "speakers in blend:", len(k["speakers"]))
