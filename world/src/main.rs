//! Wake world, slice 2. Everything comes from data + a seed: things, the room, the parent (body, colours, voice),
//! speech (formant synthesis, no recordings). Headless. Each step the mind's senses are made:
//! eye = 160x90 RGB frame, ear = stereo 16 kHz sound, touch = heat + contact.
//! `cargo run --release -- --look` also writes walkthrough frames (look_*.ppm) and what he heard (ear.wav).

use std::{collections::HashMap, f32::consts::{PI, TAU}, fs, time::Instant};

const EYE_W: usize = 160;
const EYE_H: usize = 90;
const FOV: f32 = 1.1;
const RATE: usize = 16000;
const STEPS_PER_SEC: usize = 15;
const EAR_N: usize = RATE / STEPS_PER_SEC;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { let mut s = self.0; s ^= s << 13; s ^= s >> 7; s ^= s << 17; self.0 = s; s }
    fn f(&mut self) -> f32 { (self.next() >> 40) as f32 / (1u64 << 24) as f32 }
    fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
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

struct Phone { voiced: bool, noise: f32, f: [f32; 3], len: f32, gap: f32 }

struct Body { height: f32, width: f32, skin: [f32; 3], shirt: [f32; 3], legs: [f32; 3] }
struct Voice { f0: f32, scale: f32, breath: f32 }
/// How the moment colours speech. pitch/loud are multipliers; slow > 1 = slower; rise = how much pitch jumps up.
struct Mood { pitch: f32, range: f32, rise: f32, slow: f32, loud: f32, breath: f32 }
const CALM: Mood = Mood { pitch: 1.0, range: 0.12, rise: 0.04, slow: 1.1, loud: 0.7, breath: 0.03 };
const SCARED: Mood = Mood { pitch: 1.4, range: 0.35, rise: 0.25, slow: 0.75, loud: 1.0, breath: 0.08 };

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
            len: num(&m, "len", 0, 100.0), gap: num(&m, "gap", 0, 0.0) })).collect();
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

    /// A being's speech, made from scratch (voice round 1, see docs/VOICE.md).
    /// Throat: a real glottal pulse shape (folds open slowly, snap shut, stay closed), with jitter (pitch varies a
    /// little every cycle), shimmer (loudness too), slow drift and breath noise riding on the airflow.
    /// The moment (mood) sets pitch, range, speed, loudness and breathiness. Mouth: three resonances per sound (round 2).
    fn speak(&mut self, word: &str, v: &Voice, mood: &Mood) -> Vec<f32> {
        let seq = self.words[word].clone();
        let total: f32 = seq.iter().map(|p| self.phones[p].len + self.phones[p].gap).sum::<f32>() * mood.slow;
        let (mut out, mut t_ms, mut st) = (vec![], 0.0f32, [[0f32; 2]; 3]);
        let (mut phase, mut period_f0, mut period_amp, mut last_flow) = (0.0f32, v.f0, 1.0f32, 0.0f32);
        let drift = self.rng.f() * TAU;
        for p in &seq {
            let (voiced, noise, f, len, gap) = { let ph = &self.phones[p]; (ph.voiced, ph.noise, ph.f, ph.len * mood.slow, ph.gap * mood.slow) };
            out.extend(std::iter::repeat(0.0).take((gap * RATE as f32 / 1000.0) as usize));
            t_ms += gap;
            let n = (len * RATE as f32 / 1000.0) as usize;
            for i in 0..n {
                let tsec = (t_ms + i as f32 * 1000.0 / RATE as f32) / 1000.0;
                let prog = tsec * 1000.0 / total;
                // pitch contour: mood lifts it; scared rises fast then drops, calm just falls gently
                let shape = mood.rise * (prog * PI).sin() - mood.range * prog;
                let wobble = 0.012 * (TAU * 5.0 * tsec + drift).sin() + 0.02 * (TAU * 0.7 * tsec + drift * 2.0).sin();
                let f0 = v.f0 * mood.pitch * (1.0 + shape + wobble);
                phase += period_f0 / RATE as f32;
                if phase >= 1.0 {                                       // a new cycle of the folds: jitter + shimmer
                    phase -= 1.0;
                    period_f0 = f0 * (1.0 + self.rng.range(-0.012, 0.012));
                    period_amp = 1.0 + self.rng.range(-0.06, 0.06);
                }
                // Rosenberg pulse: opening 40% of the cycle, closing 16%, then shut
                let flow = if phase < 0.4 { 0.5 * (1.0 - (PI * phase / 0.4).cos()) }
                           else if phase < 0.56 { (PI * (phase - 0.4) / 0.32).cos() } else { 0.0 } * period_amp;
                let glottal = (flow - last_flow) * 20.0;                // what leaves the lips is the change in flow
                last_flow = flow;
                let breath = (self.rng.f() * 2.0 - 1.0) * (v.breath + mood.breath) * (0.3 + flow);
                let src = if voiced { glottal + breath * 0.5 } else { 0.0 } + noise * (self.rng.f() * 2.0 - 1.0) * 0.3;
                let mut y = 0.0;
                for k in 0..3 {
                    let a = (-PI * [80.0, 110.0, 150.0][k] / RATE as f32).exp();
                    let o = (1.0 - a) * src + 2.0 * a * (TAU * f[k] * v.scale / RATE as f32).cos() * st[k][0] - a * a * st[k][1];
                    st[k][1] = st[k][0]; st[k][0] = o;
                    y += o * [1.0, 0.6, 0.3][k];
                }
                let env = (i as f32 / (0.012 * RATE as f32)).min(1.0) * ((n - i) as f32 / (0.02 * RATE as f32)).min(1.0);
                out.push(y * env);
            }
            t_ms += len;
        }
        let peak = out.iter().fold(1e-6f32, |m, s| m.max(s.abs()));
        out.iter().map(|s| s / peak * 0.5 * mood.loud).collect()
    }

    /// A new being for a role: body, colours and voice all drawn from the seed, never hand-picked.
    fn born(&mut self, role: Props) -> Being {
        let r = &mut self.rng;
        let tone = r.f();
        let skin = [0.30 + 0.45 * tone, 0.18 + 0.37 * tone, 0.10 + 0.32 * tone];
        let hue = r.f() * TAU;
        let shirt = [0.5 + 0.35 * hue.cos(), 0.5 + 0.35 * (hue + 2.1).cos(), 0.5 + 0.35 * (hue + 4.2).cos()];
        let legs = [r.range(0.1, 0.35), r.range(0.1, 0.3), r.range(0.15, 0.4)];
        let height = r.range(0.62, 0.74);
        let voice = Voice { f0: 230.0 - 180.0 * height + r.range(-10.0, 10.0), scale: 1.0 - (height - 0.68) * 0.6, breath: r.range(0.02, 0.08) };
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
                b.say = self.speak(&word, &b.voice, if near_fire < 1.0 { &SCARED } else { &CALM }); b.say_at = 0; b.quiet = quiet;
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

fn wav(path: &str, s: &[f32]) {
    let data: Vec<u8> = s.iter().flat_map(|v| ((v.clamp(-1.0, 1.0) * 32000.0) as i16).to_le_bytes()).collect();
    let mut h = b"RIFF".to_vec();
    h.extend((36 + data.len() as u32).to_le_bytes());
    h.extend(b"WAVEfmt ");
    h.extend(16u32.to_le_bytes()); h.extend(1u16.to_le_bytes()); h.extend(2u16.to_le_bytes());
    h.extend((RATE as u32).to_le_bytes()); h.extend((RATE as u32 * 4).to_le_bytes());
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
    if std::env::args().any(|a| a == "--voices") {
        // voice round samples: man, woman, child (typical pitch and tube length), each calm then scared, silence between
        let mut w = World::load(dir, 7);
        let mut all = vec![];
        for (who, f0, scale) in [("man", 110.0, 1.0), ("woman", 205.0, 1.17), ("child", 280.0, 1.32)] {
            for (m, mood) in [("calm", &CALM), ("scared", &SCARED)] {
                let s = w.speak("hot", &Voice { f0, scale, breath: 0.05 }, mood);
                println!("{who} {m}: {:.2}s", s.len() as f32 / RATE as f32);
                for x in s { all.push(x); all.push(x); }
                all.extend(std::iter::repeat(0.0).take(RATE));
            }
        }
        wav("voices.wav", &all);
        println!("wrote voices.wav");
        return;
    }
    let mut w = World::load(dir, 0x9E3779B97F4A7C15);
    let role = records(&fs::read_to_string(format!("{dir}/data/roles.txt")).unwrap(), "role").into_iter().find(|r| r.0 == "parent").unwrap().1;
    let mut beings = vec![w.born(role)];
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
