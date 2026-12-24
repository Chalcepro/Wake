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

### Chalce's judgement on round 1 (2026-12-24)
- Heard "not", not "hot". It fails all three of "please repeat that": **too fast, too quiet, sounds odd**.
- **Default delivery = clear, like someone reading aloud / a narrator**: bold, takes its time, every sound pronounced.
  Each sound blends into the next (e.g. "not": n stressed a little, then blended into o), then a short silent pause
  before a stop consonant, then the t as a quick noise burst, like a hi-hat. Everyone speaks in that format by default,
  edited a little faster or slower per person.
- **"Say that again" mode**: slower still, every sound as clear as possible, expression mostly gone, same voice.
- **A voice is not its pitch.** Who someone is comes from many things together:
  - their own **pronunciation quirks**: particular sounds come out their own way (his own R; "directory" comes out
    closer to "directowy"); a person can sound like someone else on one word only;
  - their **colour**: which frequency bands are strong, how wide they are, where most of the voice's energy sits;
  - how much **noise** their voice lets through (breath, rasp);
  - a **living texture**: a person-specific random wobble applied to every sound while they speak (not room reverb);
  - loudness and style.
  These overlap between people: some men sound like women and the other way round, and someone can sing like a
  famous singer but not talk like them. So voices come from one continuous, overlapping space, not man/woman bins.
- Room reverb and distance fall-off still wanted too.
- **Round 2 (2026-12-24), from that judgement:** default delivery is now clear/narrator (x1.4 slower, louder,
  first sounds stressed); "repeat" mode (x2 slower, flatter, sounds pushed to their clearest shape); the mouth
  glides from each sound into the next; h takes the next vowel's shape; t = silent closure then a fast-dying burst.
  Identity is no longer just pitch: own resonance colour, resonance width, fold open time (soft/pressed), rasp, breath,
  own wobble rate/depth and slow random drift, and pronunciation quirks (some sounds shifted their own way), all from
  one overlapping space. Room: distance makes it quieter and duller, plus a simple reverb.
  Sample `docs/voice-round2.wav` (15 s): three people (leaning small / middle / large), each: "hot" normal, "hot"
  repeated, "no hot" scared; then person 2 saying "hot" from 6 m across a room. Not yet judged.

### Chalce's judgement on round 2 (2026-12-24)
- Reminds him of the uncanny valley / analog horror.
- Everything is **muffled together, super blurry**: "hot" could be heard as "fro"/"plo". Needs a **tube**, like an
  amplifier, so each sound keeps its own presence. Each sound needs "screen time": **morphed** together, not blurred.
- The **t sounds like a nail tapping glass**, not a hi-hat. A hi-hat is noise, cut short, with a very low fall-off
  (or an abrupt end that still leaves a little background noise fading from the voice).
- New test word: **"I"**: "a" into "y", with an extra sound at the end like a soft "e", as a pitch bend. Sounds like
  this can be kept as extra "letters" in the repo's sound list.

### Identity from pi (Chalce, 2026-12-24)
Each being is a position in pi: the digits from there become who they are (body, voice, role, likes, dislikes, when
they get up), like the people in Free Guy. Fixed at birth: if it comes out sounding like a woman, that is how they
are. They may change it by living, but it is never re-rolled.
- **Round 3 (2026-12-24), from that judgement:** the mouth is now a **tube**: five resonances chained (throat feeds
  mouth), F4/F5 from the person's size, so the clear upper part survives. Each sound morphs into its shape over 25%
  and then holds it ("screen time"). t = silent closure, then a wide hiss (not a ringing tone) with a sharp start,
  quick fall and a soft breathy tail. New sound "y" (a long glide, for the end of "I"), words "I" and "hi"; the voice
  bends down at the end of a word. Sample `docs/voice-round3.wav`: three people, each "I" normal, "I" repeated,
  "hot" normal; then person 2's "I" from across a room. Not yet judged.

### Chalce's judgement on round 3 (2026-12-24)
- Wants **12-16 resonances** for development quality, even if heavier (a GPU may come later).
- **"I" sounds like "hi"**: there is hiss at the start. Vowels must be **almost pure**, like the clean shapes a bowed
  metal plate makes at the right notes (Chladni figures); the in-between notes are just noise. Close to perfect
  oscillation, never perfectly perfect.
- Noise belongs to consonants. "house": noise at the start, blending into a clean vowel, then back into noise. Like
  a dolphin: splash out of the sea, glide clean through the air, splash back in. A word of only vowels glides all
  the way through.
- "hot": the pause before the t is far too long, which makes it sound strange.

### Pi, refined (Chalce, 2026-12-24)
Not "the next digits are the being". Like a word search: in pi's seemingly random digits, the stretches that form a
valid pattern are beings/things (like spotting "concert" right after the non-word "woticon", or "real" crossing
another line). The in-between stretches feed the world's background randomness: colours, elements, weather, day and
night, the moon's path. Still fixed by position, still nobody hand-picks.
- **Round 4 (2026-12-24), from that judgement:** speech is made at 48 kHz (studio rate; the world's ears still get
  16 kHz, averaged down). The tube has **16 resonances**: the 3 each sound sets plus 13 above them about every 1 kHz,
  each nudged by the person's colour. **Vowels are pure**: breath only appears next to a consonant (the splash),
  never at a bare vowel start; jitter 0.4%, shimmer 3%, rasp rarer and lighter (healthy-voice levels). t closure
  shortened (40 ms before slowing). Measured purity (clean tone vs hiss, steady part of each vowel, checked tool:
  perfect tone 50 dB, tone + 10% hiss 19 dB): round 3 ranged -7 to 17 dB, round 4 15-28 dB (real voices ~20).
  Note: changing the rasp range reshuffled the seed, so the three people are new ones (244 / 153 / 147 Hz).
  Sample `docs/voice-round4.wav`: same order as round 3. Not yet judged.

### Chalce's judgement on round 4 (2026-12-24)
- Liking it: close to a **game character voice**. Well pronounced, but **not much bass or depth**.
- "I" is now closer to "I" than "hi", though still slightly "hi".
- "hot": keep the gap between o and t but **reduce** it; the o should **fade out**; the t is **too sharp**, like
  tapping on wood. It should be like a light tap from a drumstick on an **open** hi-hat (a closed hi-hat is too abrupt).
- **Round 5 (2026-12-24), from that judgement:** t = light tap on an open hi-hat: high airy hiss (6.5 + 9 kHz, wide),
  3 ms soft start, 30 ms fall + 110 ms gentle tail, quieter (0.55). Closure before it 14 ms (was 40); a sound before a
  t fades out over 90 ms into it. Depth: some of the airflow itself is mixed in (chest, more for bigger people):
  energy under 300 Hz 7% -> 26%. A word's first sound starts softer and clean (45 ms). Vowel purity kept (15-21 dB).
  The added trait reshuffled the seed again: new people (244 / 199 / 122 Hz). Sample `docs/voice-round5.wav`.

### Chalce's judgement on round 5 (2026-12-24)
- "I" is not bad, and fine inside a sentence. But the body has to push air out to speak, and it recovers:
  - a **word said alone** gets an effect after it (the air finishing); a **sentence** gets it once, after the whole
    sentence; words inside a sentence just flow;
  - a sentence (or lone word) that **starts with a consonant** gets an effect at its start too.
- The t sounds like a sound designer's explosion: a **sound effect made of several sounds**, not a sound. A sound is
  one thing, usually with just a fade in or out. Stop imitating drums.
- **Morph like early AI video**: when an old AI video turned the camera around a character, instead of correctly
  passing through the side and then the back, it warped straight from one view into the other, both melting together.
  Sounds should change that way: a vowel **warps directly into** the consonant (and back), one continuous sound, not
  a pause and then a separate burst.
- **Round 6 (2026-12-24), from that judgement:** sounds **warp** into each other: the tube shape, the buzz-vs-hiss
  mix and the strength all melt from one sound to the next, so a word is one continuous sound; only the very start
  fades in and the very end fades out. t is no longer a closure + burst: the o's buzz melts into hiss over half the
  t while the mouth shape slides. **Body air effects**: a breath of air before a consonant start, and the air running
  out after the last word (a lone word, or once at the end of a sentence; words inside a sentence just flow).
  Found and fixed the "explosion": a chain of 16 resonances boosts high frequencies enormously, so hiss sent through
  it came out ~200x the vowel. Hiss now has its own path at the front of the mouth (where it is really made), shaped
  by the same morphing mouth; level set so consonants are about a third of a vowel. Same people as round 5.
  New `--trace word` mode prints loudness/brightness every 30 ms. Sample `docs/voice-round6.wav`: per person
  "I", "hot", "no I hot" (a sentence); then "I" from across a room.

### Seeing sound (2026-12-24)
`tools/spectro.py` draws spectrograms (frequencies over time, loudness on top) so rounds can be checked by eye.
Chalce asked for it because Claude can't hear. References: the CoalOS letter/word clips (Piper voices: alan, joe...)
and, when he records one, Chalce's own voice: used **only to measure** how real sounds look (where hiss sits, how
long transitions take), never copied. `world -- --trace word --who N` writes `trace.wav` for one word.
Lesson: the first comparison was wrong because trace.wav was mono samples in a stereo file (fixed).

### Chalce's judgement on round 6 (2026-12-24)
- The reverb is too strong.

- **Round 7 (2026-12-24), from the spectrogram vs real "hat" and "i":** reverb about a third as wet. h and the breath
  before a consonant start: shorter and fainter (they were a 0.2 s wall of hiss). t: a short real closure again (real
  speech has one, ~40 ms) then one short burst in one band (~4.5 kHz) at about a fifth of the vowel, own filter
  memory (removed a click). Slightly faster (x1.2, words were 50% longer than the reference). Words peak early and
  ease off instead of a flat block; start stress eases smoothly (removed a click). High-frequency balance measured
  against references: ours -30 dB (5-10 kHz vs 0.1-1 kHz), references -27 and -33. Sheet:
  `docs/voice-round7-vs-reference.png`. Sample `docs/voice-round7.wav` (same order as round 6).

### Chalce's judgement on round 7 (2026-12-24)
- Heard roughly "hioi, hi, hot, I" - the order is "I", "hot", "no I hot" per person; one person's "hot" was muffled.
- **The deeper the voice, the more pronounced it must be.** Like a cable: thick or thin, it must pass the same
  information. Deep voices need more effort to stay clear (some talk louder).
- Recorded himself saying hot, not, cut, short, rot, wrong, tongue (used only to measure, kept off the repo).

- **Round 8 (2026-12-24), measured against Chalce's recording:** his "o" carries energy right up to ~8 kHz (bands
  1-8 kHz sit about 15-30 dB under the bass); ours sat 30-70 dB under - that was the muffle. Fixes: the folds snap
  shut faster (open 90% / close 10%), the upper resonances are sharper, the top low-pass is off, and a new
  **effort** trait per person (bigger = deeper voice = more effort) lifts a broad band around 4.5 kHz. Now
  ~3-35 dB under, inside his range for all three people. His t is a short release then a long breathy tail
  centred 4-8 kHz (~0.15-0.25 s): ours now does the same, and no extra end-breath after a final t.
  Sheet: `docs/voice-round8-vs-chalce.png` (his one "hot" shown; the recording itself is not stored).

### Chalce's judgement on round 8 (2026-12-24)
- "Not giving." The lone "I" sounds like "HEOI": remove it. The far-away echo sample is unnecessary: remove it.
- Real "hot" is crisp: h, the vowel, then t. **t = the tongue tip taps just behind the top teeth and lets go into a
  quick s-like hiss that fades fast** (not a hi-hat, not a held s). **s** is that hiss held longer and stronger.
  **y** is a low buzz, like a bee close to the mic.

- **Round 9 (2026-12-24):** samples are now "hot", "yes", "no hot" per person (lone "I" and the echo removed).
  t: 35 ms tap closure, then one ~6 kHz hiss fading in ~30 ms. New phones: s (held hiss), e, and y as a voiced
  buzz with air in it; new word "yes". Fix: going into a hiss, the buzz now stops before the mouth moves (the moving
  buzz squealed up to 9 kHz). Sample `docs/voice-round9.wav`.

### Chalce's judgement on round 9 (2026-12-24)
- Keeps hearing "Ue" / "Hu er" and doesn't like it. Move on to sentences.

- **Round 10 (2026-12-24), first sentences:** "hi", "no it is hot", "yes I see you", "is it hot" per person.
  A sentence is now one breath: the words' sounds melt into each other (before, each word was its own utterance
  with a gap, its own fade and its own loudness). The o of "hot" opened toward "ah" (the old one sat near u, a
  likely cause of "hu-er"); h shorter. New phones u, ee; words it, is, see, you. Ease-off over a sentence gentler.

### Chalce's judgement on round 10 (2026-12-24)
- "Japanese horror": the words are there ("yes, I see you") but it sounds like something trying to mimic speech
  with no format to mimic. Agreed direction: stop pure hand-tuning; rules keep WHO and HOW, a learned mouth makes
  the actual sound.

- **Round 11 (2026-12-24):** fixed a loud spike where a hiss turned into a buzz (s -> ee): the mouth now gets into
  place first, then the buzz starts. First learned-mouth test: `tools/mouth_bridge.py` feeds Wake's rule voice as a
  carrier into the Formant repo's learned mouth (v2.1, 36 real men's voices); each Wake person gets a made-up blend
  from a seed. Samples: `docs/voice-round11.wav` (rules) and `docs/voice-round11-learned-mouth.wav` (same sentences,
  learned mouth). The mouth was trained on men only, so the higher-voiced person is out of its range.

### Chalce's judgement on round 11 (2026-12-24)
- Heard "Hi, UeI is her, yes I see you, ueI is her": the n of "no" is lost, and "hot" at a sentence end comes out
  as "her". Train if possible, else proceed.

- **Round 12 (2026-12-24):** n is now a quiet low hum (mouth closed, sound through the nose) that opens suddenly
  into the vowel; the t's hiss is stronger, so a final "hot" keeps its t after the sentence has eased off.
  Training the mouth more would not fix this: it re-says what the carrier says, so lost sounds must be fixed here
  first. Samples `docs/voice-round12.wav` and `docs/voice-round12-learned-mouth.wav`.

### Settled (2026-12-24)
Chalce: "Let's just go with this." Round 12 is the voice for now (rules + optional learned mouth). Hand-tuning rounds stop; reopen only if a sound is lost.
