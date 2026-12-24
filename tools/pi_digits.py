"""Writes the first N digits of pi (after the "3.") to world/data/pi.txt. Offline, exact (mpmath).
    py -3.12 tools/pi_digits.py [N=1000000]
The world reads beings, things and its background weather from these digits (docs/IDENTITY.md)."""
import os, sys, time, mpmath
n = int(sys.argv[1]) if len(sys.argv) > 1 else 1_000_000
t = time.time()
mpmath.mp.dps = n + 20
s = mpmath.nstr(mpmath.pi, n + 10, strip_zeros=False)[2:2 + n]
out = os.path.join(os.path.dirname(__file__), "..", "world", "data", "pi.txt")
open(out, "w").write(s)
print(f"wrote {len(s):,} digits of pi in {time.time() - t:.1f}s; starts {s[:12]}")
