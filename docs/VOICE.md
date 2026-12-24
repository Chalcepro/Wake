# Wake voices: spec and round log

Read this before changing how beings speak (`world/src/main.rs` `speak()`, `world/data/phones.txt`, `words.txt`).
Same method as the Brim water effect (waterbill-ng `app/static/effects/water/AI.md`): rounds, each written down here.

## Goal (Chalce, 2026-12-24)
- Voices that sound like real people: a woman sounds like a woman, a man like a man, a child like a child.
- **Nobody real.** Every voice is drawn from a procedural space (body + seed). Like the digits of pi, a big enough
  space will by chance contain voices close to real people; that is accepted, but no voice is ever aimed at, copied
  from or recorded from anyone.
- **Real physics, simplified smartly**: the way games do it. Model what actually makes the sound (folds, breath,
  the tube of the throat and mouth), but with cheap approximations, never a full simulation.
- **Intonation never flat.** Pitch, loudness and speed change all the time, in layers added on top of each other
  (sentence shape + word stress + breath + tiny wobble), so it never sounds like a computer.
- **The moment drives it.** The same word comes out differently with the situation: scared, calm, tired, angry,
  far away, shouting across a room.
- **Slow and steady.** One round at a time. Chalce listens and judges each round; corrections go in the log below.

## Plan (to be done round by round)
1. Throat: a real glottal pulse shape (open/close, not a click), breath noise riding on it, jitter and shimmer.
2. Mouth as a tube: a few sections whose widths move smoothly from sound to sound (coarticulation), length from the
   being's body (bigger body = longer tube = deeper resonances).
3. Prosody layers: sentence shape, stress, mood (pitch range, speed, loudness, breathiness).
4. The room: distance and walls change the sound before it reaches the ear.
5. Checks against published measurements of real speech (vowel resonances and pitch ranges for men, women and
   children), not against anyone's recordings.

## Round log
- **Round 0 (slice 2, 2026-12-24):** source = plain pulse train + breath noise, three fixed resonances per sound,
  pitch falls across the word. Says "hot". Expected to sound robotic. Not yet judged.
- **Round 1 (2026-12-24):** throat rebuilt. Rosenberg glottal pulse (folds open over 40% of a cycle, close over
  16%, then shut), output = change in airflow; jitter +-1.2% and shimmer +-6% per cycle; slow drift (5 Hz and 0.7 Hz);
  breath noise riding on the airflow. Moods: CALM (gentle fall, slower, softer) and SCARED (x1.4 pitch, jumps up then
  drops, 25% faster, louder, breathier). The parent uses SCARED once he is within 1 cell of fire.
  Sample `docs/voice-round1.wav`: "hot" by man / woman / child, each calm then scared. Measured pitch: man 109 / 165 Hz,
  woman 208 / 320, child 271 / 444 (typical real ranges: men ~85-155, women ~165-255, children ~250-300 calm).
  Mouth unchanged (round 2). Not yet judged.
