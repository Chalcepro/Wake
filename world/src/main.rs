//! Wake world, slice 2. Everything comes from data + a seed: things, the room, the parent (body, colours, voice),
//! speech (formant synthesis, no recordings). Headless. Each step the mind's senses are made:
//! eye = 160x90 RGB frame, ear = stereo 16 kHz sound, touch = heat + contact.
//! `cargo run --release -- --look` also writes walkthrough frames (look_*.ppm) and what he heard (ear.wav).

use std::{collections::HashMap, f32::consts::{PI, TAU}, fs, time::Instant};

const EYE_W: usize = 160;
const EYE_H: usize = 90;
const FOV: f32 = 1.1;
const RATE: usize = 16000;
const SR: usize = 48000;   // speech is made at studio rate, then brought down to the ears' RATE
const TUBE: usize = 16;    // resonances in the throat+mouth tube
const HISS: f32 = 1.5;      // hiss level at the front of the mouth: consonants about a third of a vowel
const STEPS_PER_SEC: usize = 15;
const EAR_N: usize = RATE / STEPS_PER_SEC;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { let mut s = self.0; s ^= s << 13; s ^= s >> 7; s ^= s << 17; self.0 = s; s }
    fn f(&mut self) -> f32 { (self.next() >> 40) as f32 / (1u64 << 24) as f32 }
    fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
}

/// Anything that hands out numbers 0..1: the world's own dice (Rng) or a stretch of pi (Digits).
trait Draw {
    fn f(&mut self) -> f32;
    fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
}
impl Draw for Rng { fn f(&mut self) -> f32 { Rng::f(self) } }

/// A stretch of pi read 4 digits at a time (0000..9999 -> 0..1), wrapping round the stretch.
struct Digits<'a> { d: &'a [u8], i: usize }
impl Draw for Digits<'_> {
    fn f(&mut self) -> f32 {
        let mut v = 0u32;
        for _ in 0..4 { v = v * 10 + self.d[self.i % self.d.len()] as u32; self.i += 1; }
        v as f32 / 10000.0
    }
}

/// Pi as a word search (docs/IDENTITY.md). Nobody picks anything: the digits are fixed and so are the rules.
/// - a BEING is a palindrome of 7+ digits (reads the same both ways, like a body's left and right); it and the
///   GENOME digits after it are who they are
/// - a THING is a run of 4+ equal digits; the digit is what it is made of, the run's length how much
/// - everything in between is the world's BACKGROUND: weather, sky colour, wind, the moon's path, read in order
struct Pi { d: Vec<u8>, beings: Vec<(usize, usize)>, things: Vec<(usize, u8, usize)>, background: Vec<u8> }
const GENOME: usize = 200;
impl Pi {
    fn load(dir: &str) -> Pi {
        let s = fs::read_to_string(format!("{dir}/data/pi.txt")).expect("no data/pi.txt: run  py -3.12 tools/pi_digits.py");
        let d: Vec<u8> = s.bytes().filter(|b| b.is_ascii_digit()).map(|b| b - b'0').collect();
        let n = d.len();
        let mut used = vec![false; n];
        let (mut beings, mut things) = (vec![], vec![]);
        let mut i = 0;
        while i + GENOME < n {                                          // longest palindrome starting here (7..=15)
            let found = (7..=15).rev().find(|&l| i + l <= n && (0..l / 2).all(|k| d[i + k] == d[i + l - 1 - k]));
            if let Some(l) = found {
                beings.push((i, l));
                for u in &mut used[i..(i + l + GENOME).min(n)] { *u = true; }
                i += l + GENOME;
            } else { i += 1; }
        }
        let mut i = 0;
        while i < n {
            let mut j = i;
            while j < n && d[j] == d[i] { j += 1; }
            if j - i >= 4 && !used[i] { things.push((i, d[i], j - i)); for u in &mut used[i..j] { *u = true; } }
            i = j;
        }
        let background = (0..n).filter(|&k| !used[k]).map(|k| d[k]).collect();
        Pi { d, beings, things, background }
    }
    fn genome(&self, b: usize) -> Digits<'_> { let (p, l) = self.beings[b]; Digits { d: &self.d[p..p + l + GENOME], i: 0 } }
}

/// One day's background, read in order from pi's in-between digits.
struct Day { sky: [f32; 3], cloud: f32, wind: f32, moon: f32 }
fn day_from(r: &mut impl Draw) -> Day {
    let hue = r.f() * TAU;
    let cloud = r.f() * r.f();                                          // most days clear-ish, some heavy
    let blue = [0.45 + 0.1 * hue.cos(), 0.6 + 0.08 * (hue + 2.0).cos(), 0.85];
    let grey = [0.62, 0.64, 0.66];
    let sky = [0, 1, 2].map(|k| blue[k] + (grey[k] - blue[k]) * cloud);
    Day { sky, cloud, wind: r.f() * r.f() * 12.0, moon: r.range(-15.0, 15.0) }
}

type Props = HashMap<String, Vec<String>>;

/// Lines like `kind name key=v v v other=v` -> (name, props). Bare tokens before any key go under "_".
fn records(text: &str, kind: &str) -> Vec<(String, Props)> {
    let mut out = vec![];
    for line in text.lines() {
        let mut it = line.split_whitespace();
        if it.next() != Some(kind) { continue; }
        let Some(name) = it.next() else { continue };
        let (mut m, mut key) = (Props::new(), "_".to_string());
        for tok in it {
            if let Some((k, v)) = tok.split_once('=') { key = k.to_string(); m.entry(key.clone()).or_default().push(v.into()); }
            else { m.entry(key.clone()).or_default().push(tok.into()); }
        }
        out.push((name.to_string(), m));
    }
    out
}
fn num(m: &Props, k: &str, i: usize, d: f32) -> f32 { m.get(k).and_then(|v| v.get(i)).and_then(|s| s.parse().ok()).unwrap_or(d) }

#[derive(Clone)]
struct Thing { colour: [f32; 3], solid: bool, burns: u16, wet: bool }

struct Phone { voiced: bool, noise: f32, f: [f32; 3], len: f32, gap: f32, next: bool, amp: f32, glide: f32, burst: bool }

struct Body { height: f32, width: f32, skin: [f32; 3], shirt: [f32; 3], legs: [f32; 3] }
/// Who a voice is: far more than pitch (docs/VOICE.md). Drawn from one continuous, overlapping space.
struct Voice {
    f0: f32,              // speaking pitch, Hz
    scale: f32,           // size of throat + mouth: >1 = smaller = higher resonances
    fmul: [f32; 3],       // own colour: each resonance nudged its own way
    bw: f32,              // how wide the resonances are (narrow = ringing, wide = dull)
    open: f32,            // how long the folds stay open per cycle (more = softer/breathier, less = brighter/pressed)
    breath: f32, rasp: f32,              // how much noise the voice lets through
    trem: (f32, f32), flutter: f32,      // living texture: own wobble rate + depth, own slow random drift
    quirks: Vec<(String, [f32; 3])>,     // own pronunciation: certain sounds come out shifted
    chest: f32,                          // how much body/bass the voice carries
    effort: f32,                         // how hard they push the upper bands out (more for deeper voices)
}
/// How the moment colours speech. pitch/loud multiply; slow > 1 = slower; rise = how much pitch jumps up;
/// careful > 1 = every sound pushed further toward its clearest shape.
struct Mood { pitch: f32, range: f32, rise: f32, slow: f32, loud: f32, breath: f32, careful: f32 }
const NORMAL: Mood = Mood { pitch: 1.0, range: 0.15, rise: 0.08, slow: 1.2, loud: 0.85, breath: 0.0, careful: 1.0 };
const REPEAT: Mood = Mood { pitch: 1.0, range: 0.05, rise: 0.02, slow: 2.0, loud: 1.0, breath: 0.0, careful: 1.25 };
const SCARED: Mood = Mood { pitch: 1.4, range: 0.35, rise: 0.25, slow: 0.95, loud: 1.0, breath: 0.08, careful: 1.0 };

/// A new voice. size 0..1 leans small..large, but every trait also has its own spread, so they overlap.
fn voice_from(r: &mut impl Draw, size: f32) -> Voice {
    let f0 = (265.0 - 165.0 * size) * (r.range(-0.18, 0.18)).exp();
    let scale = (1.3 - 0.33 * size) * (1.0 + r.range(-0.06, 0.06));
    let mut quirks = vec![];
    for p in ["o", "a", "i", "n"] { if r.f() < 0.35 { quirks.push((p.to_string(), [1.0 + r.range(-0.14, 0.14), 1.0 + r.range(-0.12, 0.12), 1.0 + r.range(-0.08, 0.08)])); } }
    Voice {
        f0, scale, fmul: [1.0 + r.range(-0.07, 0.07), 1.0 + r.range(-0.07, 0.07), 1.0 + r.range(-0.07, 0.07)],
        bw: r.range(0.75, 1.5), open: r.range(0.38, 0.65), breath: r.range(0.005, 0.05), rasp: r.range(0.0, 0.12) * r.f() * r.f(),
        trem: (r.range(3.5, 7.0), r.range(0.004, 0.03)), flutter: r.range(0.004, 0.02), quirks,
        chest: (0.6 + 1.4 * size) * r.range(0.7, 1.3),
        effort: (2.0 + 3.0 * size) * r.range(0.8, 1.2),
    }
}

struct Being {
    x: f32, y: f32, role: Props, body: Body, voice: Voice,
    say: Vec<f32>, say_at: usize, quiet: u32, goal: Option<(f32, f32)>,
}

struct Me { x: f32, y: f32, angle: f32, pitch: f32 }

struct World {
    w: usize, h: usize,
    kinds: Vec<Thing>, names: HashMap<String, usize>,
    cell: Vec<usize>, fuel: Vec<u16>, fire: Vec<u16>,
    phones: HashMap<String, Phone>, words: HashMap<String, Vec<String>>,
    rng: Rng, tick: u64,
}

impl World {
    fn load(dir: &str, seed: u64) -> World {
        let read = |f: &str| fs::read_to_string(format!("{dir}/data/{f}")).unwrap();
        let (mut kinds, mut names) = (vec![], HashMap::new());
        for (name, m) in records(&read("things.txt"), "thing") {
            let c = |i| num(&m, "colour", i, 255.0) / 255.0;
            names.insert(name, kinds.len());
            kinds.push(Thing { colour: [c(0), c(1), c(2)], solid: num(&m, "solid", 0, 0.0) > 0.0, burns: num(&m, "burns", 0, 0.0) as u16, wet: num(&m, "wet", 0, 0.0) > 0.0 });
        }
        let phones = records(&read("phones.txt"), "phone").into_iter().map(|(n, m)| (n, Phone {
            voiced: num(&m, "voiced", 0, 1.0) > 0.0, noise: num(&m, "noise", 0, 0.0),
            f: [num(&m, "F", 0, 500.0), num(&m, "F", 1, 1500.0), num(&m, "F", 2, 2500.0)],
            len: num(&m, "len", 0, 100.0), gap: num(&m, "gap", 0, 0.0),
            next: num(&m, "next", 0, 0.0) > 0.0, amp: num(&m, "amp", 0, 1.0),
            glide: num(&m, "glide", 0, 0.25), burst: num(&m, "burst", 0, 0.0) > 0.0 })).collect();
        let words = records(&read("words.txt"), "word").into_iter().map(|(n, m)| (n, m["_"].clone())).collect();
        let map = read("start.txt");
        let rows: Vec<&str> = map.lines().filter(|l| !l.starts_with("# ") && !l.is_empty()).collect();
        let (h, w) = (rows.len(), rows[0].len());
        let mut wd = World { w, h, cell: vec![0; w * h], fuel: vec![0; w * h], fire: vec![0; w * h], kinds, names, phones, words, rng: Rng(seed), tick: 0 };
        for (y, r) in rows.iter().enumerate() {
            for (x, c) in r.chars().enumerate() {
                let i = y * w + x;
                wd.cell[i] = wd.names[match c { '#' => "wall", 'w' => "wood", 'g' => "grass", '~' => "water", _ => "floor" }];
                wd.fuel[i] = wd.kinds[wd.cell[i]].burns;
                if c == 'f' { wd.fuel[i] = 3000; wd.fire[i] = 8; }
            }
        }
        wd
    }

    /// The world's rules for one step. Fire needs fuel, uses it, spreads to neighbours that can burn, never into water.
    fn step(&mut self) {
        self.tick += 1;
        let ash = self.names["ash"];
        for i in (0..self.cell.len()).filter(|&i| self.fire[i] > 0).collect::<Vec<_>>() {
            if self.fuel[i] == 0 { self.fire[i] = 0; if self.kinds[self.cell[i]].burns > 0 { self.cell[i] = ash; } continue; }
            self.fuel[i] -= 1;
            let (x, y) = ((i % self.w) as i32, (i / self.w) as i32);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= self.w as i32 || ny >= self.h as i32 { continue; }
                let n = ny as usize * self.w + nx as usize;
                if self.fire[n] == 0 && self.fuel[n] > 0 && !self.kinds[self.cell[n]].wet && self.rng.next() % 100 < 3 { self.fire[n] = 4; }
            }
        }
    }

    fn blocked(&self, x: f32, y: f32) -> bool { self.solid(x.floor() as i32, y.floor() as i32).is_some() }
    fn solid(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 { return Some(usize::MAX); }
        let i = y as usize * self.w + x as usize;
        if self.kinds[self.cell[i]].solid { Some(i) } else { None }
    }
    /// Shortest walk from a to b over open cells (breadth-first). Returns where to head next: the next cell's
    /// centre, or b itself once in the same cell. None if there is no way.
    fn route(&self, a: (f32, f32), b: (f32, f32)) -> Option<(f32, f32)> {
        let cell = |p: (f32, f32)| (p.1.floor() as i32 * self.w as i32 + p.0.floor() as i32) as usize;
        let (start, goal) = (cell(a), cell(b));
        if start == goal { return Some(b); }
        if goal >= self.cell.len() || self.kinds[self.cell[goal]].solid { return None; }
        let mut from = vec![usize::MAX; self.cell.len()];
        from[goal] = goal;
        let mut q = std::collections::VecDeque::from([goal]);           // search backwards from the goal
        while let Some(c) = q.pop_front() {
            if c == start { break; }
            let (x, y) = ((c % self.w) as i32, (c / self.w) as i32);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if self.solid(x + dx, y + dy).is_some() { continue; }
                let n = (y + dy) as usize * self.w + (x + dx) as usize;
                if from[n] == usize::MAX { from[n] = c; q.push_back(n); }
            }
        }
        let next = *from.get(start)?;
        if next == usize::MAX { return None; }
        Some(if next == goal { b } else { ((next % self.w) as f32 + 0.5, (next / self.w) as f32 + 0.5) })
    }

    fn fires(&self) -> Vec<(f32, f32, f32)> {
        (0..self.fire.len()).filter(|&i| self.fire[i] > 0).map(|i| ((i % self.w) as f32 + 0.5, (i / self.w) as f32 + 0.5, self.fire[i] as f32)).collect()
    }
    fn day(&self) -> f32 { 0.55 + 0.45 * ((self.tick as f32) / 2400.0 * TAU).cos() }

    /// Several words with short pauses between them.
    fn say(&mut self, words: &[&str], v: &Voice, mood: &Mood) -> Vec<f32> {
        // a sentence is one breath: its words' sounds run together and melt into each other, like inside a word
        let key = words.join(" ");
        if !self.words.contains_key(&key) {
            let seq = words.iter().flat_map(|w| self.words[*w].clone()).collect();
            self.words.insert(key.clone(), seq);
        }
        self.speak(&key, v, mood, true, true)
    }

    /// A being's speech, made from scratch (voice round 6, see docs/VOICE.md). Made at SR (48 kHz).
    /// Throat: glottal pulse with this person's open time, jitter/shimmer, rasp, breath, own wobble and drift.
    /// Tube: TUBE resonances in a chain (the throat feeds the mouth). Sounds WARP into each other: the tube shape,
    /// the buzz-vs-hiss mix and the strength all melt from one sound to the next, so a word is one continuous sound.
    /// start/end: this word begins / ends what is being said, so the body's air effects are added there
    /// (a breath of air before a consonant start, the air running out after the last word).
    fn speak(&mut self, word: &str, v: &Voice, mood: &Mood, start: bool, end: bool) -> Vec<f32> {
        struct P { voiced: bool, noise: f32, f: [f32; 3], len: f32, gap: f32, next: bool, amp: f32, glide: f32, burst: bool }
        let seq = self.words[word].clone();
        let ph: Vec<P> = seq.iter().map(|p| {
            let x = &self.phones[p];
            let mut f = x.f;
            if !x.burst {
                if let Some((_, q)) = v.quirks.iter().find(|q| &q.0 == p) { for k in 0..3 { f[k] *= q[k]; } }
                let neutral = [500.0, 1500.0, 2500.0];
                for k in 0..3 { f[k] = (neutral[k] + (f[k] - neutral[k]) * mood.careful) * v.fmul[k] * v.scale; }
            }
            P { voiced: x.voiced, noise: x.noise, f, len: x.len * mood.slow, gap: x.gap * mood.slow, next: x.next, amp: x.amp, glide: x.glide, burst: x.burst }
        }).collect();
        let mut ph = ph;
        let is_vowel = |p: &P| p.voiced && p.amp >= 1.0;
        if start && !is_vowel(&ph[0]) {                                     // air begins before a consonant start
            let f = ph[0].f;
            ph.insert(0, P { voiced: false, noise: 0.3, f, len: 30.0 * mood.slow, gap: 0.0, next: false, amp: 0.07, glide: 0.0, burst: false });
        }
        if end && !ph[ph.len() - 1].burst {                                 // the air runs out after the last sound (a t already is that breath)
            let f = ph[ph.len() - 1].f;
            ph.push(P { voiced: false, noise: 0.35, f, len: 200.0 * mood.slow, gap: 0.0, next: false, amp: 0.12, glide: 0.35, burst: false });
        }
        let total: f32 = ph.iter().map(|p| p.len + p.gap).sum();
        let last_voiced = ph.iter().rposition(|p| p.voiced).unwrap_or(0);
        // one resonance of the tube (Klatt style: passes low sounds at full strength, rings at f, width bw)
        // the front of the mouth, where hiss is made (teeth, tongue tip): a band of noise that peaks at f, no louder
        let front = |st: &mut [f32; 4], x: f32, f: f32, bw: f32| {
            let w0 = TAU * f.min(SR as f32 * 0.45) / SR as f32;
            let al = w0.sin() * bw / (2.0 * f);
            let (a0, a1, a2) = (1.0 + al, -2.0 * w0.cos(), 1.0 - al);
            let y = (al * x - al * st[1] - a1 * st[2] - a2 * st[3]) / a0;
            st[1] = st[0]; st[0] = x; st[3] = st[2]; st[2] = y; y
        };
        let res = |st: &mut [f32; 2], x: f32, f: f32, bw: f32| {
            let c = -(-TAU * bw / SR as f32).exp();
            let b = 2.0 * (-PI * bw / SR as f32).exp() * (TAU * f / SR as f32).cos();
            let y = (1.0 - b - c) * x + b * st[0] + c * st[1];
            st[1] = st[0]; st[0] = y; y
        };
        let (mut out, mut t_ms, mut st, mut fr) = (vec![], 0.0f32, [[0f32; 2]; TUBE], [[0f32; 4]; 3]);
        let (mut phase, mut period_f0, mut period_amp, mut last_flow, mut drift, mut odd) = (0.0f32, v.f0, 1.0f32, 0.0f32, 0.0f32, false);
        let mut flow_avg = 0.3f32;
        let (mut lp, mut pres) = ([0f32; 2], [0f32; 4]);
        const LP: f32 = 1.0;                                                // no top trim (measured: it muffled the voice)
        let tr0 = self.rng.f() * TAU;
        let mut cur_f = ph[0].f;
        let (mut cur_vm, mut cur_nm, mut cur_amp) = (if ph[0].voiced { 1.0f32 } else { 0.0 }, ph[0].noise, ph[0].amp);
        let last = ph.len() - 1;
        // the rest of the tube: 13 more resonances above the three each sound sets, spaced as in a real tube
        // (about every 1 kHz for an adult), each a little off by the person's own colour
        let upper: Vec<f32> = (3..TUBE).map(|k| (k as f32 + 0.5) * 1000.0 * v.scale * (1.0 + 0.02 * ((k as f32 * 2.3 + v.fmul[2] * 17.0).sin()))).collect();
        for j in 0..ph.len() {
            let p = &ph[j];
            out.extend(std::iter::repeat(0.0).take((p.gap * SR as f32 / 1000.0) as usize));
            t_ms += p.gap;
            let target = if p.next && j + 1 < ph.len() { ph[j + 1].f } else { p.f };
            let from = if j == 0 || p.gap > 0.0 { target } else { cur_f };
            let (from_vm, from_nm, from_amp) = (cur_vm, cur_nm, cur_amp);
            let (to_vm, to_nm) = (if p.voiced { 1.0f32 } else { 0.0 }, p.noise);
            let n = (p.len * SR as f32 / 1000.0) as usize;
            // (stress is now smooth, below)
            for i in 0..n {
                let tsec = (t_ms + i as f32 * 1000.0 / SR as f32) / 1000.0;
                let prog = tsec * 1000.0 / total;
                let hiss = self.rng.f() * 2.0 - 1.0;
                if p.burst {
                    // t: the tongue lets go behind the top teeth into one quick s-like hiss that fades fast
                    let e = (1.0 - (-(i as f32) / (0.001 * SR as f32)).exp()) * (-(i as f32) / (0.03 * SR as f32)).exp();   // tap, then a quick-fading hiss
                    out.push(front(&mut fr[2], hiss, p.f[0], 4500.0) * e * p.amp * 4.0);
                    continue;
                }
                let g = (i as f32 / (p.glide * n as f32).max(1.0)).min(1.0);
                let g = g * g * (3.0 - 2.0 * g);
                // into a hiss: the buzz stops first, then the mouth moves (else the moving buzz squeals)
                // and out of a hiss: the mouth gets into place first, then the buzz starts
                let (stop, go) = (to_vm < from_vm, to_vm > from_vm);
                let gf = if stop { ((g - 0.3) / 0.7).clamp(0.0, 1.0) } else if go { (g / 0.5).min(1.0) } else { g };
                let gv = if stop { (g / 0.35).min(1.0) } else if go { ((g - 0.4) / 0.6).clamp(0.0, 1.0) } else { g };
                for k in 0..3 { cur_f[k] = from[k] + (target[k] - from[k]) * gf; }
                cur_vm = from_vm + (to_vm - from_vm) * gv;                    // buzz melts into hiss (or back)
                cur_nm = from_nm + (to_nm - from_nm) * g;
                cur_amp = from_amp + (p.amp - from_amp) * g;
                drift += (self.rng.f() - 0.5) * v.flutter * 0.02 - drift * 0.0008;
                let mut shape = mood.rise * (prog * PI).sin() - mood.range * prog;
                if j == last_voiced { shape -= 0.08 * (i as f32 / n as f32).powi(2); }      // the voice bends down at the end
                let wobble = v.trem.1 * (TAU * v.trem.0 * tsec + tr0).sin() + drift;
                let f0 = v.f0 * mood.pitch * (1.0 + shape + wobble);
                phase += period_f0 / SR as f32;
                if phase >= 1.0 {
                    phase -= 1.0; odd = !odd;
                    period_f0 = f0 * (1.0 + self.rng.range(-0.004, 0.004));          // jitter ~0.4%, as in healthy voices
                    period_amp = (1.0 + self.rng.range(-0.03, 0.03)) * if odd { 1.0 - v.rasp } else { 1.0 };
                }
                let (tp, tn) = (v.open * 0.9, v.open * 0.1);                 // folds snap shut: that snap feeds the upper bands
                let flow = if phase < tp { 0.5 * (1.0 - (PI * phase / tp).cos()) }
                           else if phase < tp + tn { (PI * (phase - tp) / (2.0 * tn)).cos() } else { 0.0 } * period_amp;
                // what leaves the lips is mostly the change in airflow, plus some of the flow itself: chest and depth
                let glottal = (flow - last_flow) * 12.0 + (flow - flow_avg) * v.chest;
                flow_avg += (flow - flow_avg) * 0.002;
                last_flow = flow;
                // vowels stay almost pure: breath only next to a consonant (the splash), never at a bare vowel start
                let near_cons = |k: Option<usize>| k.map_or(false, |k| !ph[k].voiced || ph[k].f[0] < 320.0 && ph[k].amp < 1.0);
                let edge_in = if near_cons(j.checked_sub(1)) { (-(i as f32) / (0.03 * SR as f32)).exp() } else { 0.0 };
                let edge_out = if near_cons(Some(j + 1).filter(|&k| k < ph.len())) { (-((n - i) as f32) / (0.03 * SR as f32)).exp() } else { 0.0 };
                let breath = hiss * (v.breath + mood.breath) * (0.04 + edge_in.max(edge_out)) * (0.3 + flow);
                let mut y = cur_vm * (glottal + breath * 0.6);
                for k in 0..TUBE {
                    let (fk, bk) = if k < 3 { (cur_f[k], [70.0, 90.0, 140.0][k]) } else { (upper[k - 3], 120.0 + 30.0 * (k - 3) as f32) };
                    if fk < SR as f32 * 0.45 { y = res(&mut st[k], y, fk, bk * v.bw); }
                }
                // hiss is made near the front of the mouth, so only the mouth's own upper shape colours it;
                // it follows the same morphing shape as the voice, so buzz and hiss melt into each other
                let fh = front(&mut fr[0], hiss, cur_f[1].max(900.0), 700.0) + 0.6 * front(&mut fr[1], hiss, cur_f[2].max(1800.0), 900.0);
                y += cur_nm * fh * HISS;
                // one continuous sound: it only fades in at the very start and out at the very end
                let attack = if j == 0 { (i as f32 / (0.045 * SR as f32)).min(1.0).powf(1.5) }
                    else if ph[j - 1].burst { (i as f32 / (0.03 * SR as f32)).min(1.0) } else { 1.0 };
                let release = if j == last { (((n - i) as f32) / n as f32).powf(1.6) }
                    else if ph[j + 1].gap > 0.0 { ((n - i) as f32 / (0.05 * SR as f32)).min(1.0).powf(1.5) } else { 1.0 };
                // a real word peaks early and eases off; it is never a flat block
                let q = prog.min(1.0); let ease = 1.0 - 0.3 * q * q * (3.0 - 2.0 * q);
                let stress = 1.0 + 0.15 * (1.0 - (prog / 0.35).min(1.0));       // the start is said boldly, easing off smoothly
                // real voices fade above ~5 kHz: two gentle low-pass steps (the chained tube alone stays too bright)
                lp[0] += (y - lp[0]) * LP; lp[1] += (lp[0] - lp[1]) * LP;
                // presence: lips and breath carry the upper bands out; a deeper (bigger) voice has to push harder to
                // stay as clear, like the same signal through a thicker cable (docs/VOICE.md, round 7 judgement)
                let clear = lp[1] + front(&mut pres, lp[1], 4500.0, 4500.0) * v.effort;   // a broad lift centred ~4.5 kHz
                out.push(clear * attack * release * ease * cur_amp * stress);
            }
            t_ms += p.len;
        }
        let peak = out.iter().fold(1e-6f32, |m, s| m.max(s.abs()));
        out.iter().map(|s| s / peak * 0.85 * mood.loud).collect()
    }

    /// The room: the same sound heard from further away is quieter, duller and wetter (simple Schroeder reverb).
    fn room(dry: &[f32], size: f32, dist: f32) -> Vec<f32> {
        let n = dry.len() + SR;
        let (mut out, mut lp) = (vec![0f32; n], 0.0f32);
        let dull = (1.0 / (1.0 + dist * 0.35)).max(0.15);
        let near: Vec<f32> = (0..n).map(|i| { let x = if i < dry.len() { dry[i] } else { 0.0 }; lp += (x - lp) * dull; lp }).collect();
        let mut wet = vec![0f32; n];
        for d in [1116.0f32, 1188.0, 1277.0, 1356.0] {
            let d = (d * (SR as f32 / 44100.0) * size) as usize;
            let mut buf = vec![0f32; n];
            for i in 0..n { buf[i] = near[i] + if i >= d { buf[i - d] * 0.7 } else { 0.0 }; wet[i] += buf[i] * 0.25; }
        }
        for d in [556usize, 441] {
            let d = (d as f32 * (SR as f32 / 44100.0)) as usize;
            let mut buf = vec![0f32; n];
            for i in 0..n { let back = if i >= d { buf[i - d] } else { 0.0 }; buf[i] = wet[i] + back * 0.5; wet[i] = back - buf[i] * 0.5; }
        }
        let (dg, wg) = (1.0 / (1.0 + dist * dist * 0.08), (dist / (dist + 4.0)) * 0.14);
        for i in 0..n { out[i] = near[i] * dg + wet[i] * wg; }
        out
    }

    /// A new being for a role: body, colours and voice all drawn from the seed, never hand-picked.
    /// A being from pi: `genome` is their stretch of digits, so the same position is always the same person.
    fn born(&mut self, role: Props, r: &mut impl Draw) -> Being {
        let tone = r.f();
        let skin = [0.30 + 0.45 * tone, 0.18 + 0.37 * tone, 0.10 + 0.32 * tone];
        let hue = r.f() * TAU;
        let shirt = [0.5 + 0.35 * hue.cos(), 0.5 + 0.35 * (hue + 2.1).cos(), 0.5 + 0.35 * (hue + 4.2).cos()];
        let legs = [r.range(0.1, 0.35), r.range(0.1, 0.3), r.range(0.15, 0.4)];
        let height = r.range(0.62, 0.74);
        let size = ((height - 0.6) / 0.16).clamp(0.0, 1.0);
        let voice = voice_from(r, size);
        let body = Body { height, width: r.range(0.17, 0.24), skin, shirt, legs };
        let (mut x, mut y) = (1.5, 1.5);
        for _ in 0..200 {
            let (cx, cy) = (self.rng.range(1.0, self.w as f32 - 1.0), self.rng.range(1.0, self.h as f32 - 1.0));
            if !self.blocked(cx, cy) { (x, y) = (cx, cy); break; }
        }
        Being { x, y, role, body, voice, say: vec![], say_at: 0, quiet: 0, goal: None }
    }

    /// What a being does this step: its role decides what it watches and how it judges.
    fn live(&mut self, b: &mut Being, me: &Me, log: &mut Vec<String>) {
        let fires = self.fires();
        let near_fire = fires.iter().map(|f| ((f.0 - me.x).powi(2) + (f.1 - me.y).powi(2)).sqrt()).fold(99.0f32, f32::min);
        let d_me = ((b.x - me.x).powi(2) + (b.y - me.y).powi(2)).sqrt();
        let (watch, warn, quiet, speed) = (num(&b.role, "watch", 0, 6.0), num(&b.role, "warn", 0, 2.0), num(&b.role, "quiet", 0, 40.0) as u32, num(&b.role, "speed", 0, 0.03));
        b.quiet = b.quiet.saturating_sub(1);
        if d_me < watch && near_fire < warn {
            b.goal = Some((me.x, me.y));                                   // worried: goes toward the child
            if b.quiet == 0 {
                let word = b.role.get("says").map(|v| v[0].clone()).unwrap_or("no".into());
                b.say = down(&self.speak(&word, &b.voice, if near_fire < 1.0 { &SCARED } else { &NORMAL }, true, true)); b.say_at = 0; b.quiet = quiet;
                log.push(format!("step {}: parent ({:.1} away) says \"{word}\" (him {:.1} from fire)", self.tick, d_me, near_fire));
            }
        } else if b.goal.is_none() || self.rng.f() < 0.004 {
            let (gx, gy) = (b.x + self.rng.range(-3.0, 3.0), b.y + self.rng.range(-3.0, 3.0));
            if !self.blocked(gx, gy) { b.goal = Some((gx, gy)); }
        }
        if let Some((gx, gy)) = b.goal {
            let (dx, dy) = (gx - b.x, gy - b.y);
            let d = (dx * dx + dy * dy).sqrt();
            if d < 0.9 { if d_me >= watch || near_fire >= warn { b.goal = None; } }
            else {
                // walk the route around walls: head for the next cell on the shortest path
                match self.route((b.x, b.y), (gx, gy)) {
                    Some((wx, wy)) => {
                        let (ex, ey) = (wx - b.x, wy - b.y);
                        let e = (ex * ex + ey * ey).sqrt().max(1e-4);
                        let (nx, ny) = (b.x + ex / e * speed.min(e), b.y + ey / e * speed.min(e));
                        if !self.blocked(nx, ny) { b.x = nx; b.y = ny; } else { b.goal = None; }
                    }
                    None => b.goal = None,                                  // no way there
                }
            }
        }
    }

    /// The eye: a small screen-like frame of what is in view, made off-screen. pitch shifts the horizon (look up/down).
    fn see(&self, me: &Me, beings: &[Being], heat: f32, out: &mut [u8]) {
        let (fires, day) = (self.fires(), self.day());
        let light = |x: f32, y: f32| {
            let glow: f32 = fires.iter().map(|f| f.2 * 0.5 / (1.0 + (f.0 - x).powi(2) + (f.1 - y).powi(2))).sum();
            (day * 0.8 + glow).min(1.6)
        };
        let horizon = EYE_H as f32 / 2.0 + me.pitch;
        let mut zbuf = [99.0f32; EYE_W];
        let mut px = vec![[0f32; 3]; EYE_W * EYE_H];
        for col in 0..EYE_W {
            let a = me.angle + FOV * (col as f32 / EYE_W as f32 - 0.5);
            let (dx, dy) = (a.cos(), a.sin());
            let (mut mx, mut my) = (me.x.floor() as i32, me.y.floor() as i32);
            let (sx, sy) = (if dx > 0.0 { 1 } else { -1 }, if dy > 0.0 { 1 } else { -1 });
            let (ddx, ddy) = ((1.0 / dx).abs(), (1.0 / dy).abs());
            let mut tx = if dx > 0.0 { (mx as f32 + 1.0 - me.x) * ddx } else { (me.x - mx as f32) * ddx };
            let mut ty = if dy > 0.0 { (my as f32 + 1.0 - me.y) * ddy } else { (me.y - my as f32) * ddy };
            let (mut dist, mut hit, mut flame) = (20.0f32, usize::MAX, None);
            for _ in 0..64 {
                if tx < ty { dist = tx; tx += ddx; mx += sx; } else { dist = ty; ty += ddy; my += sy; }
                if flame.is_none() && mx >= 0 && my >= 0 && (mx as usize) < self.w && (my as usize) < self.h {
                    let i = my as usize * self.w + mx as usize;
                    if self.fire[i] > 0 && !self.kinds[self.cell[i]].solid { flame = Some((dist + 0.5, self.fire[i] as f32)); }
                }
                if let Some(i) = self.solid(mx, my) { hit = i; break; }
            }
            let dist = dist.max(0.05) * (a - me.angle).cos();
            zbuf[col] = dist;
            let wall_h = EYE_H as f32 / dist;
            for row in 0..EYE_H {
                let y = row as f32 + 0.5 - horizon;
                let (mut c, lum);
                if y.abs() < wall_h / 2.0 {
                    c = if hit == usize::MAX { self.kinds[self.names["wall"]].colour } else { self.kinds[self.cell[hit]].colour };
                    if hit != usize::MAX && self.fire[hit] > 0 { c = [1.0, 0.5, 0.1]; }
                    lum = light(me.x + dx * dist, me.y + dy * dist) / (1.0 + dist * 0.15);
                } else {
                    let fd = (EYE_H as f32 / 2.0) / y.abs().max(0.5);
                    let (fx, fy) = (me.x + dx * fd, me.y + dy * fd);
                    c = if y > 0.0 {
                        let (cx, cy) = (fx.floor() as i32, fy.floor() as i32);
                        if cx >= 0 && cy >= 0 && (cx as usize) < self.w && (cy as usize) < self.h { self.kinds[self.cell[cy as usize * self.w + cx as usize]].colour } else { [0.3; 3] }
                    } else { [0.55, 0.5, 0.45] };
                    lum = light(fx, fy) / (1.0 + fd * 0.15);
                }
                if let Some((fd, f)) = flame {
                    let top = (0.5 - 0.45 * f / 8.0) * EYE_H as f32 / fd;
                    if fd < dist && y > top && y < 0.5 * EYE_H as f32 / fd {
                        let flick = ((self.tick as usize * 7 + row * 13 + col * 3) % 5) as f32 * 0.06;
                        px[row * EYE_W + col] = [1.0, 0.4 + flick, 0.05]; continue;
                    }
                }
                px[row * EYE_W + col] = [c[0] * lum, c[1] * lum, c[2] * lum];
            }
        }
        // beings: upright figures (legs, body, head) from their own procedural body, hidden behind walls
        for b in beings {
            let (dx, dy) = (b.x - me.x, b.y - me.y);
            let mut rel = dy.atan2(dx) - me.angle;
            while rel > PI { rel -= TAU; }
            while rel < -PI { rel += TAU; }
            let perp = (dx * dx + dy * dy).sqrt() * rel.cos();
            if rel.abs() > FOV / 2.0 + 0.4 || perp < 0.2 { continue; }
            let (cx, scale) = ((rel / FOV + 0.5) * EYE_W as f32, EYE_H as f32 / perp);
            let lum = light(b.x, b.y) / (1.0 + perp * 0.15);
            let h = b.body.height;
            for (lo, hi, half, c) in [(0.0, 0.47 * h, 0.45, b.body.legs), (0.47 * h, 0.85 * h, 0.5, b.body.shirt), (0.86 * h, h, 0.28, b.body.skin)] {
                let hw = half * b.body.width * scale;
                for col in ((cx - hw).max(0.0) as usize)..((cx + hw).min(EYE_W as f32).max(0.0) as usize) {
                    if zbuf[col] < perp { continue; }
                    let (y0, y1) = (horizon + (0.5 - hi) * scale, horizon + (0.5 - lo) * scale);
                    for row in (y0.max(0.0) as usize)..(y1.min(EYE_H as f32).max(0.0) as usize) {
                        px[row * EYE_W + col] = [c[0] * lum, c[1] * lum, c[2] * lum];
                    }
                }
            }
        }
        // heat haze: like the old consoles' per-line tricks, each row slides sideways a little when he is near fire
        for row in 0..EYE_H {
            let shift = (heat * 2.5 * ((row as f32 * 0.7) + self.tick as f32 * 0.9).sin()).round() as i32;
            for col in 0..EYE_W {
                let src = (col as i32 + shift).clamp(0, EYE_W as i32 - 1) as usize;
                let c = px[row * EYE_W + src];
                let o = (row * EYE_W + col) * 3;
                for ch in 0..3 { out[o + ch] = (c[ch] * 255.0).clamp(0.0, 255.0) as u8; }
            }
        }
    }

    /// The ears: stereo sound for one step. Speech and fire crackle, quieter with distance, louder on the near side.
    fn hear(&mut self, me: &Me, beings: &mut [Being], out: &mut [f32]) {
        out.iter_mut().for_each(|s| *s = 0.0);
        let place = |x: f32, y: f32| {
            let (dx, dy) = (x - me.x, y - me.y);
            let right = 0.5 + 0.5 * (dy.atan2(dx) - me.angle).sin();
            let att = 1.0 / (1.0 + (dx * dx + dy * dy) * 0.15);
            (att * (1.0 - right), att * right)
        };
        for b in beings.iter_mut() {
            let (l, r) = place(b.x, b.y);
            for i in 0..EAR_N {
                if b.say_at >= b.say.len() { break; }
                let s = b.say[b.say_at];
                b.say_at += 1;
                out[2 * i] += s * l;
                out[2 * i + 1] += s * r;
            }
        }
        for (fx, fy, f) in self.fires() {
            let (l, r) = place(fx, fy);
            if l + r < 0.02 { continue; }
            let mut pop = 0.0f32;
            for i in 0..EAR_N {
                if self.rng.f() < 0.0015 { pop = self.rng.range(0.2, 0.6); }
                let s = (self.rng.f() * 2.0 - 1.0) * 0.02 * f / 8.0 + pop * (self.rng.f() * 2.0 - 1.0);
                pop *= 0.92;
                out[2 * i] += s * l;
                out[2 * i + 1] += s * r;
            }
        }
    }

    /// Touch: warmth on the skin from fires nearby, and contact if he is touching one.
    fn touch(&self, me: &Me) -> [f32; 2] {
        let fires = self.fires();
        let heat: f32 = fires.iter().map(|f| f.2 / 8.0 / (1.0 + ((f.0 - me.x).powi(2) + (f.1 - me.y).powi(2)) * 3.0)).sum();
        let contact = fires.iter().any(|f| ((f.0 - me.x).powi(2) + (f.1 - me.y).powi(2)).sqrt() < 0.65);
        [heat.min(1.0), if contact { 1.0 } else { 0.0 }]
    }
}

/// 48 kHz speech -> the ears' 16 kHz (average of each 3 samples: a simple low-pass, then keep one).
fn down(s: &[f32]) -> Vec<f32> { s.chunks(SR / RATE).map(|c| c.iter().sum::<f32>() / c.len() as f32).collect() }

fn wav(path: &str, s: &[f32]) { wav_at(path, s, RATE) }
fn wav_at(path: &str, s: &[f32], rate: usize) {
    let data: Vec<u8> = s.iter().flat_map(|v| ((v.clamp(-1.0, 1.0) * 32000.0) as i16).to_le_bytes()).collect();
    let mut h = b"RIFF".to_vec();
    h.extend((36 + data.len() as u32).to_le_bytes());
    h.extend(b"WAVEfmt ");
    h.extend(16u32.to_le_bytes()); h.extend(1u16.to_le_bytes()); h.extend(2u16.to_le_bytes());
    h.extend((rate as u32).to_le_bytes()); h.extend((rate as u32 * 4).to_le_bytes());
    h.extend(4u16.to_le_bytes()); h.extend(16u16.to_le_bytes());
    h.extend(b"data"); h.extend((data.len() as u32).to_le_bytes()); h.extend(data);
    fs::write(path, h).unwrap();
}

fn ppm(path: &str, frame: &[u8]) {
    let mut p = format!("P6 {EYE_W} {EYE_H} 255\n").into_bytes();
    p.extend_from_slice(frame);
    fs::write(path, p).unwrap();
}

fn main() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let look = std::env::args().any(|a| a == "--look");
    if let Some(word) = std::env::args().skip_while(|a| a != "--trace").nth(1) {
        // loudness and brightness of one word every 30 ms, for checking a voice round without listening
        let mut w = World::load(dir, 7);
        let mut r = Rng(0xA5A5_1234_9876_0001);
        let v: Vec<Voice> = [0.15f32, 0.5, 0.85].iter().map(|&sz| voice_from(&mut r, sz)).collect();
        let who = std::env::args().skip_while(|a| a != "--who").nth(1).and_then(|n| n.parse::<usize>().ok()).unwrap_or(3);
        let s = w.say(&word.split('-').collect::<Vec<_>>(), &v[who - 1], &NORMAL);
        wav_at("trace.wav", &s.iter().flat_map(|&x| [x, x]).collect::<Vec<_>>(), SR);   // the file is stereo: both ears
        for c in s.chunks(SR * 3 / 100) {
            let rms = (c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt();
            let zc = c.windows(2).filter(|p| (p[0] < 0.0) != (p[1] < 0.0)).count() as f32 / (c.len() as f32 / SR as f32) / 2.0;
            println!("{:5.2}s loud {:.3} bright {:4.1}k {}", 0.0, rms, zc / 1000.0, "#".repeat((rms * 100.0) as usize));
        }
        return;
    }
    if std::env::args().any(|a| a == "--pi") {                         // a census of what pi holds
        let pi = Pi::load(dir);
        println!("{} digits: {} beings, {} things, {} background digits", pi.d.len(), pi.beings.len(), pi.things.len(), pi.background.len());
        let mut w = World::load(dir, 7);
        let role = records(&fs::read_to_string(format!("{dir}/data/roles.txt")).unwrap(), "role").into_iter().find(|r| r.0 == "parent").unwrap().1;
        for b in 0..8 {
            let (p, l) = pi.beings[b];
            let x = w.born(role.clone(), &mut pi.genome(b));
            let word: String = pi.d[p..p + l].iter().map(|d| (b'0' + d) as char).collect();
            println!("being {b}: digit {p:>6} \"{word}\"  height {:.2}  voice {:.0} Hz  skin {:.2}  quirks {:?}",
                x.body.height, x.voice.f0, x.body.skin[0], x.voice.quirks.iter().map(|q| q.0.clone()).collect::<Vec<_>>());
        }
        let stuff = ["air", "water", "earth", "stone", "wood", "clay", "iron", "salt", "fire", "glass"];
        for &(p, d, l) in pi.things.iter().take(6) { println!("thing at digit {p:>6}: {} x{l}", stuff[d as usize]); }
        let mut bg = Digits { d: &pi.background, i: 0 };
        for day in 1..=5 {
            let x = day_from(&mut bg);
            println!("day {day}: sky ({:.2} {:.2} {:.2}) cloud {:.0}% wind {:.1} m/s moon path {:+.0} deg", x.sky[0], x.sky[1], x.sky[2], x.cloud * 100.0, x.wind, x.moon);
        }
        return;
    }
    if std::env::args().any(|a| a == "--voices") {
        // voice round samples: three people drawn from the space (leaning small / middle / large), each saying
        // "hot" normally, "hot" as if asked to repeat, "no hot" scared; then the middle one from across a room.
        let mut w = World::load(dir, 7);
        let mut r = Rng(0xA5A5_1234_9876_0001);
        let people: Vec<Voice> = [0.15f32, 0.5, 0.85].iter().map(|&sz| voice_from(&mut r, sz)).collect();
        let mut all = vec![];
        let put = |all: &mut Vec<f32>, s: Vec<f32>| { for x in s { all.push(x); all.push(x); } all.extend(std::iter::repeat(0.0).take(SR * 2 / 3 * 2)); };
        for (i, v) in people.iter().enumerate() {
            println!("person {}: pitch {:.0} Hz, size {:.2}, open {:.2}, rasp {:.2}, breath {:.2}, wobble {:.1} Hz, quirks {:?}",
                i + 1, v.f0, v.scale, v.open, v.rasp, v.breath, v.trem.0, v.quirks.iter().map(|q| q.0.clone()).collect::<Vec<_>>());
            for word in [&["hi"][..], &["no", "it", "is", "hot"], &["yes", "I", "see", "you"], &["is", "it", "hot"]] { let s = w.say(word, v, &NORMAL); put(&mut all, s); }
        }
        wav_at("voices.wav", &all, SR);
        println!("wrote voices.wav");
        return;
    }
    let mut w = World::load(dir, 0x9E3779B97F4A7C15);
    let role = records(&fs::read_to_string(format!("{dir}/data/roles.txt")).unwrap(), "role").into_iter().find(|r| r.0 == "parent").unwrap().1;
    let pi = Pi::load(dir);
    let mut beings = vec![w.born(role, &mut pi.genome(0))];          // the first being in pi is the parent
    let b = &beings[0];
    println!("parent born at ({:.1}, {:.1}): height {:.2}, voice pitch {:.0} Hz", b.x, b.y, b.body.height, b.voice.f0);
    // a stand-in for the mind: walks toward the hearth, looking at it (later the mind decides this itself)
    let mut me = Me { x: 13.5, y: 3.5, angle: PI, pitch: 0.0 };
    let (mut frame, mut ear, mut heard, mut log) = (vec![0u8; EYE_W * EYE_H * 3], vec![0f32; EAR_N * 2], vec![], vec![]);
    let t = Instant::now();
    let steps = 330;
    for s in 0..steps {
        let (dx, dy) = (3.5 - me.x, 2.5 - me.y);
        let d = (dx * dx + dy * dy).sqrt();
        if d > 0.55 { me.x += dx / d * 0.04; me.y += dy / d * 0.04; }
        me.angle = dy.atan2(dx);
        me.pitch = if s >= 320 { 22.0 } else { 0.0 };                  // last frames: looks up
        w.step();
        let mut bs = std::mem::take(&mut beings);
        for b in bs.iter_mut() { w.live(b, &me, &mut log); }
        beings = bs;
        let feel = w.touch(&me);
        w.see(&me, &beings, feel[0], &mut frame);
        w.hear(&me, &mut beings, &mut ear);
        heard.extend_from_slice(&ear);
        if feel[1] > 0.0 && !log.iter().any(|l| l.contains("touches")) { log.push(format!("step {s}: he touches the fire (heat {:.2})", feel[0])); }
        if look && [40, 180, 300, 329].contains(&s) { ppm(&format!("look_{s}.ppm"), &frame); }
    }
    let secs = t.elapsed().as_secs_f64();
    for l in &log { println!("{l}"); }
    println!("{steps} steps (eye + ears + touch each) in {secs:.2}s = {:.0} steps/s, need {STEPS_PER_SEC}", steps as f64 / secs);
    if look {
        let b = &beings[0];
        println!("parent now at ({:.1}, {:.1})", b.x, b.y);
        let (vx, vy) = if b.x > 9.0 { (b.x - 2.5, b.y) } else { (b.x + 2.5, b.y) };   // stand 2.5 cells away, same row
        let back = Me { x: vx, y: vy, angle: (b.y - vy).atan2(b.x - vx), pitch: 0.0 };
        w.see(&back, &beings, 0.0, &mut frame); ppm("look_parent.ppm", &frame);
        wav("ear.wav", &heard); println!("wrote look_*.ppm and ear.wav ({:.1}s of what he heard)", heard.len() as f32 / 2.0 / RATE as f32); }
}
