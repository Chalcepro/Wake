# Wake: design (paper only, no code yet)

Wake is a world, and a way for a mind to wake up inside it. It stands alone: Hex can draw it, ATS or a new Coal
can live in it, but Wake depends on neither. Started 2026-12-24 after Coal 76's labelled reading rounds plateaued
(seven rounds, 0 whole words read).

## 1. The idea in one paragraph

The mind never receives labels, tokens or facts. Its senses pass raw live feeds (light, sound pressure, touch) and it
forms its own native code from them. Words only reach it the way they reach a child: someone in the world says "cat"
while a cat walks past. Good, neutral and bad come from judges, but they arrive as things in the world (a word, an
effect, a visual), and whether something was good is often only known afterwards. The world is rich, procedural and
rule-bound; the mind is an outsider in it with a purpose, who must follow its rules.

## 2. The world is places and actions

Wake describes everything as data, never as code baked into one engine:

- **Places**: where things are (a room, a road, a market stall, a river bank), with what is in them.
- **Things**: objects and beings, each with properties (hot, heavy, alive, owned by someone, edible to animals...).
- **Actions**: what can be done where (open, take, give, push, speak, trade, fight, rest), each with its rules and
  consequences.
- **Rules**: the laws every being must follow (ownership, fire burns, stealing has consequences, tributes are owed,
  wars change who may go where).

Any engine reads the same description. Hex can draw it in 3D, a tiny 2D view can draw it for fast training, and a
text view can describe it for checks. This is the "store only locations and actions" idea applied to the world itself.

## 3. Senses: raw feeds, no identification

| Sense | What passes | First size (laptop) |
|---|---|---|
| Eye | the rendered view, scanned like an old TV, frame after frame | ~160 x 90, 10-15 fps, colour |
| Ear | sound pressure at real loudness, two ears | 16 kHz, short windows |
| Touch / body | contact, pressure, heat, joint positions | a small grid per hand + body |

No sense names anything. The mind's own learned compression turns the streams into its inner code.

## 4. Words come from the world

- Beings in the world speak in the world's language (English only if the world is set to English).
- Labels happen by coincidence of senses: a cat passes, someone says "cat". Nothing is a guaranteed 1-1 truth.
- **Dream start**: the mind may begin with blurred, half-right impressions instead of clean facts, so everything
  stays open to correction. Being wrong at first is expected.

## 5. How it learns

1. **Main drive: predict the next moment** in every sense. This is learning even when no judge speaks, and it is how
   the inner code forms. (Reward alone is far too slow: game-playing systems needed hundreds of millions of frames.)
2. **Judges steer**: family or the world give good / neutral / bad (+1 / 0 / -1 underneath), delivered as a word, an
   effect or a visual. "Good" is only a sound until it has been paired with the +1 enough times.
3. **Hindsight**: value is often known only later, so the mind needs memory of what led where. The notebook
   (meaning kept as evidence, re-checked, allowed to be stale or corrected) is that memory.
4. **The judge becomes built in**: over time the mind predicts the family's judgement before it is spoken. That
   inner pass is its conscience (same mechanism as the self/conscience plan for Coal).

## 6. The body and waking up

The mind is tuned to its own senses and body. If it is moved to a different body it must **notice** ("this body is
new to me") and recalibrate, like a person getting used to new glasses. It must never run in a new body without
noticing. This keeps "portable like a USB" true: portable, with a waking-up phase.

## 7. The outsider with a purpose

The mind is in the world, not the centre of it. Wars, trade, relationships, tributes and consequences go on around
it. It does not mingle for its own sake, has a higher purpose there, and MUST follow the world's rules.

## 8. Small enough to build

Procedural first: a whole 3D shooter (.kkrieger) fits in 96 KB because it is generated, not stored. Wake should be
generated from rules and seeds, so it can be rich without huge files and can run on the laptop.

## 9. First test (the smallest real one)

One small scene. The mind only predicts the next moment, plus one rule with a judge: fire burns (-1 on touch, with a
world being saying "hot!"). Success = after a few hours it keeps away from fire without ever being told what fire is,
and reacts to the word "hot" before touching. If that works, the approach works in miniature.

## 10. Salvaged from Coal 76

Keep and reuse:
- the world and body plumbing (Luanti world, screen capture, input drivers, CoalOS),
- the ear's raw sound path (already the waveform, not text),
- judge and feeling rules (valence before labels, no hunger ever, conscience as an inner pass),
- the notebook design (memory as evidence),
- training habits (new exam questions each run, long runs in external windows, backups before changes,
  switches instead of deleting experiments),
- the lesson generators (fonts, words, screens, sounds) as things that exist in the world, not as flash cards.

Leave behind: the English-word brain, label-based lessons as the teaching method, and the letter-trained eye weights
(reference only). Coal 76's saves stay in ATS/checkpoints untouched.

## 11. Decisions (2026-12-24, Chalce)

1. **Language: English, learned, never given.** The world's beings speak English, but it only ever reaches the mind as
   sound (and as marks on signs, books, screens inside the world). He is never handed English words or tokens, so he
   picks the language up the way a child does and can change with it. A later world may have its own language
   mapped to English, so he can learn translation the same way.
2. **Everything is a judge.** The parent is the first and closest, but friends, teachers, strangers, animals and
   even plants judge too. A plant tended well grows; neglected, it wilts. That is a judgement. Most judgement is the
   world's own consequence, not a score handed out.
3. **No rendering by default.** Like ATS, the world runs headless: it is rules and data. Nothing is drawn on the
   owner's screen during training. A walkthrough view exists only when asked for, to look in.
4. **3D, built from rules and data.** The world is three-dimensional, but what it stores and passes around is rules
   and data, never English descriptions. The mind's senses are made from that data at the moment of sensing (the
   eye's small frame is produced off-screen from what is in view; the ear's sound from what is making sound nearby;
   touch from contacts), so the mind gets raw sensation and the world never "tells" it anything.

## 12. Scale and language (2026-12-24)

**Scale:** by default the world is as dense as a Project Zomboid-sized town or more (houses full of things, every
being with a home, role, job, schedule and relationships), because civilisation must be mimicked. It is Wake's own
world, not a copy of any game.

**How a laptop holds that much: detail by distance.** Everything near the mind is simulated in full (every object,
every step). Further away, the same rules run coarser and less often: a distant street simulates "the shop sold 40
loaves today" instead of every customer. When the mind walks over, that area is filled back in to full detail,
consistent with what happened while it was coarse. Nothing pops into existence; it was there all along, just
summarised.

**Language: Rust** for the world.
- As fast as C, but it refuses to build code with the memory mistakes that crash big simulations, which matters at
  this size and for a project that must keep running for years.
- Safe use of every CPU core at once for many beings (rayon), and a ready entity system for huge numbers of things
  (hecs / bevy_ecs).
- One small program, headless, no engine.
- The mind stays in **Python + PyTorch**. The world is given to Python as a module (PyO3), so frames, sound and touch
  pass in memory, with no files or network in between.
- The world's content (places, things, roles, rules) lives in plain text data files, editable without code.
