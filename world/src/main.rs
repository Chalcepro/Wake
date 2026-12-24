//! Wake world, first slice: things from data, fire that burns fuel and spreads, and the eye's small frames.
//! Headless. `cargo run --release` runs a bench; `-- --look` also writes look.ppm (a walkthrough frame) to see in.

use std::{collections::HashMap, fs, time::Instant};

const EYE_W: usize = 160;
const EYE_H: usize = 90;

#[derive(Clone)]
struct Thing { colour: [f32; 3], solid: bool, burns: u16, wet: bool }

struct World {
    w: usize, h: usize,
    kinds: Vec<Thing>, names: HashMap<String, usize>,
    cell: Vec<usize>,      // what each cell is made of
    fuel: Vec<u16>,        // what's left to burn there
    fire: Vec<u16>,        // how strongly it burns now (0 = not burning)
    seed: u64, tick: u64,
}

impl World {
    fn load(things: &str, map: &str) -> World {
        let (mut kinds, mut names) = (vec![], HashMap::new());
        for line in things.lines().filter(|l| l.starts_with("thing ")) {
            let mut it = line.split_whitespace().skip(1);
            let name = it.next().unwrap().to_string();
            let mut t = Thing { colour: [1.0; 3], solid: false, burns: 0, wet: false };
            let rest: Vec<&str> = it.collect();
            let mut i = 0;
            while i < rest.len() {
                let (k, v) = rest[i].split_once('=').unwrap_or((rest[i], ""));
                match k {
                    "colour" => { t.colour = [v.parse::<f32>().unwrap() / 255.0, rest[i + 1].parse::<f32>().unwrap() / 255.0, rest[i + 2].parse::<f32>().unwrap() / 255.0]; i += 2; }
                    "solid" => t.solid = v == "1",
                    "burns" => t.burns = v.parse().unwrap(),
                    "wet" => t.wet = v == "1",
                    _ => {}
                }
                i += 1;
            }
            names.insert(name, kinds.len());
            kinds.push(t);
        }
        let rows: Vec<&str> = map.lines().filter(|l| !l.starts_with("# ")).filter(|l| !l.is_empty()).collect();
        let (h, w) = (rows.len(), rows[0].len());
        let mut wd = World { w, h, cell: vec![0; w * h], fuel: vec![0; w * h], fire: vec![0; w * h], kinds, names, seed: 0x9E3779B97F4A7C15, tick: 0 };
        for (y, r) in rows.iter().enumerate() {
            for (x, c) in r.chars().enumerate() {
                let name = match c { '#' => "wall", 'w' => "wood", 'g' => "grass", '~' => "water", _ => "floor" };
                let i = y * w + x;
                wd.cell[i] = wd.names[name];
                wd.fuel[i] = wd.kinds[wd.cell[i]].burns;
                if c == 'f' { wd.fuel[i] = 3000; wd.fire[i] = 8; }
            }
        }
        wd
    }

    fn rand(&mut self) -> u64 { self.seed ^= self.seed << 13; self.seed ^= self.seed >> 7; self.seed ^= self.seed << 17; self.seed }

    /// One step of the world's rules. Fire needs fuel, uses it up, spreads to neighbours that can burn, never into water.
    fn step(&mut self) {
        self.tick += 1;
        let ash = self.names["ash"];
        let lit: Vec<usize> = (0..self.cell.len()).filter(|&i| self.fire[i] > 0).collect();
        for i in lit {
            if self.fuel[i] == 0 { self.fire[i] = 0; if self.kinds[self.cell[i]].burns > 0 { self.cell[i] = ash; } continue; }
            self.fuel[i] -= 1;
            let (x, y) = (i % self.w, i / self.w);
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                if nx < 0 || ny < 0 || nx >= self.w as i32 || ny >= self.h as i32 { continue; }
                let n = ny as usize * self.w + nx as usize;
                let k = &self.kinds[self.cell[n]];
                if self.fire[n] == 0 && self.fuel[n] > 0 && !k.wet && self.rand() % 100 < 3 { self.fire[n] = 4; }
            }
        }
    }

    fn solid(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 { return Some(self.names["wall"]); }
        let i = y as usize * self.w + x as usize;
        if self.kinds[self.cell[i]].solid { Some(i) } else { None }
    }

    /// Light at a cell: daylight (falls at night) plus glow from fires nearby.
    fn light(&self, x: f32, y: f32) -> f32 {
        let day = 0.55 + 0.45 * ((self.tick as f32) / 2400.0 * std::f32::consts::TAU).cos();
        let mut glow = 0.0;
        for (i, &f) in self.fire.iter().enumerate() {
            if f > 0 {
                let (fx, fy) = ((i % self.w) as f32 + 0.5, (i / self.w) as f32 + 0.5);
                glow += f as f32 * 0.5 / (1.0 + (fx - x).powi(2) + (fy - y).powi(2));
            }
        }
        (day * 0.8 + glow).min(1.6)
    }

    /// The eye: a small screen-like frame (RGB, 0-255) of what is in view, made off-screen from the world's data.
    fn see(&self, px: f32, py: f32, angle: f32, out: &mut [u8]) {
        let fov = 1.1f32;
        for col in 0..EYE_W {
            let a = angle + fov * (col as f32 / EYE_W as f32 - 0.5);
            let (dx, dy) = (a.cos(), a.sin());
            // walk the ray cell by cell (DDA) until it hits something solid; note fire it passes
            let (mut mx, mut my) = (px.floor() as i32, py.floor() as i32);
            let (sx, sy) = (if dx > 0.0 { 1 } else { -1 }, if dy > 0.0 { 1 } else { -1 });
            let (ddx, ddy) = ((1.0 / dx).abs(), (1.0 / dy).abs());
            let mut tx = if dx > 0.0 { (mx as f32 + 1.0 - px) * ddx } else { (px - mx as f32) * ddx };
            let mut ty = if dy > 0.0 { (my as f32 + 1.0 - py) * ddy } else { (py - my as f32) * ddy };
            let (mut dist, mut hit, mut flame) = (20.0f32, None, None);
            for _ in 0..64 {
                if tx < ty { dist = tx; tx += ddx; mx += sx; } else { dist = ty; ty += ddy; my += sy; }
                if flame.is_none() && mx >= 0 && my >= 0 && (mx as usize) < self.w && (my as usize) < self.h {
                    let i = my as usize * self.w + mx as usize;
                    if self.fire[i] > 0 && !self.kinds[self.cell[i]].solid { flame = Some((dist + 0.5, self.fire[i])); }
                }
                if let Some(i) = self.solid(mx, my) { hit = Some(i); break; }
            }
            let dist = dist.max(0.05) * (a - angle).cos();
            let wall_h = (EYE_H as f32 / dist).min(EYE_H as f32 * 4.0);
            for row in 0..EYE_H {
                let y = row as f32 - EYE_H as f32 / 2.0;
                let (mut c, lum);
                if y.abs() < wall_h / 2.0 {
                    let k = hit.map(|i| self.cell.get(i).copied().unwrap_or(self.names["wall"])).unwrap_or(self.names["wall"]);
                    c = self.kinds[k].colour;
                    if let Some(i) = hit { if i < self.fire.len() && self.fire[i] > 0 { c = [1.0, 0.5, 0.1]; } }
                    lum = self.light(px + dx * dist, py + dy * dist) / (1.0 + dist * 0.15);
                } else {
                    // floor below, ceiling above: find the floor cell this pixel looks at
                    let fd = (EYE_H as f32 / 2.0) / y.abs().max(0.5);
                    let (fx, fy) = (px + dx * fd, py + dy * fd);
                    c = if y > 0.0 {
                        let (cx, cy) = (fx.floor() as i32, fy.floor() as i32);
                        if cx >= 0 && cy >= 0 && (cx as usize) < self.w && (cy as usize) < self.h { self.kinds[self.cell[cy as usize * self.w + cx as usize]].colour } else { [0.3; 3] }
                    } else { [0.55, 0.5, 0.45] };
                    lum = self.light(fx, fy) / (1.0 + fd * 0.15);
                }
                if let Some((fd, f)) = flame {
                    if fd < dist && y > -(EYE_H as f32 / fd) * 0.1 * f as f32 / 8.0 && y < EYE_H as f32 / fd / 2.0 { c = [1.0, 0.45 + 0.1 * (self.tick % 3) as f32, 0.05]; }
                }
                let o = (row * EYE_W + col) * 3;
                for ch in 0..3 { out[o + ch] = (c[ch] * lum * 255.0).clamp(0.0, 255.0) as u8; }
            }
        }
    }
}

fn main() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let mut w = World::load(&fs::read_to_string(format!("{dir}/data/things.txt")).unwrap(), &fs::read_to_string(format!("{dir}/data/start.txt")).unwrap());
    let mut frame = vec![0u8; EYE_W * EYE_H * 3];
    let t = Instant::now();
    let steps = 3000;
    for s in 0..steps {
        w.step();
        w.see(13.5, 3.5, 3.4 + (s as f32 * 0.002).sin(), &mut frame);
    }
    let secs = t.elapsed().as_secs_f64();
    let burning = w.fire.iter().filter(|&&f| f > 0).count();
    let ashes = w.cell.iter().filter(|&&c| c == w.names["ash"]).count();
    println!("{steps} steps with a frame each in {secs:.2}s = {:.0} frames/s; burning now {burning}, ash cells {ashes}", steps as f64 / secs);
    if std::env::args().any(|a| a == "--look") {
        let mut w2 = World::load(&fs::read_to_string(format!("{dir}/data/things.txt")).unwrap(), &fs::read_to_string(format!("{dir}/data/start.txt")).unwrap());
        for _ in 0..40 { w2.step(); }
        w2.see(8.5, 2.5, 3.1416, &mut frame);
        let mut ppm = format!("P6 {EYE_W} {EYE_H} 255\n").into_bytes();
        ppm.extend_from_slice(&frame);
        fs::write("look.ppm", ppm).unwrap();
        println!("wrote look.ppm (what his eye gets, 160x90)");
    }
}
