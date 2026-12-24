# Identity from pi

Chalce's idea (2026-12-24): nobody in the world is designed. Everyone and everything is found in pi, like words in
a word search. The digits are fixed, the rules are fixed, so nobody hand-picks anyone, and the same position is
always the same person. Being born from pi is not re-rolled; living may change them later.

## The rules (world/src/main.rs, `Pi`)
| what | pattern in pi's digits | what the digits decide |
|---|---|---|
| **being** | a palindrome of 7-15 digits (reads the same both ways, like a body's left and right) | it plus the 200 digits after it are their **genome**: height, skin, clothes, voice (pitch, size, rasp, breath, wobble, quirks, chest, effort) |
| **thing** | a run of 4+ equal digits | the digit is what it is made of (0 air, 1 water, 2 earth, 3 stone, 4 wood, 5 clay, 6 iron, 7 salt, 8 fire, 9 glass), the run's length how much |
| **background** | every digit in between, in order | each day: sky colour, cloud, wind, the moon's path |

Genome digits are read 4 at a time (0000-9999 -> 0..1).

## What a million digits hold
`py -3.12 tools/pi_digits.py` writes `world/data/pi.txt` (1,000,000 digits, exact, offline, ~20 s; not in git).
`cargo run --release -- --pi` prints the census: **911 beings, 751 things, 808,051 background digits**.
Being 0 is at digit 639 ("1736371") and is the parent in the fire scene. More people need more digits.

## Not yet
- Things are counted but not yet placed in the world, and the background days are not yet shown on screen.
- Roles (parent, friend...) still come from roles.txt, not from pi.
- Where beings live on the map is still the world's own dice.
