//! 代谢链模型（Meijer/Gerlee 结构）：攻 E1 非手植涌现。
//!
//! 链：R --(r1)--> P1 + W（副产物）；W --(r2)--> P2。AND 门 P1≥θ ∧ P2≥θ。
//! - 通才(1,1)：R→P1+W 再用自己的 W→P2，自给自足，但付 2 份维护成本 c。
//! - P1专才(1,0)：R→P1+W，W 作为副产物入池（自己用不上），只产 P1。
//! - P2专才(0,1)：吃池里的 W→P2，只产 P2。
//! 方向性依赖：W 只由 P1 型产生、只被 P2 型消费 → **负频率依赖**（P2 稀有→W 富余→P2 占优）。
//! 通才不再"只赢不亏"：它自给自足但 P1/P2 各只有 u-2c，比专才 u-c 少 c。

use std::env::args;

#[derive(Clone, Copy)]
struct SplitMix64(u64);
impl SplitMix64 {
    fn new(seed: u64) -> Self { SplitMix64(seed.wrapping_add(0x9E3779B97F4A7C15)) }
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z = z ^ (z >> 31);
        (z >> 11) as f64 / (1u64 << 53) as f64
    }
}

const GRID: usize = 64;
const N: usize = GRID * GRID;
const U_MAX: f64 = 2.0;

#[derive(Clone, Copy)]
struct Cell { has_r1: bool, has_r2: bool, p1: f64, p2: f64, alive: bool }

#[derive(Clone, Copy)]
struct P { c: f64, theta: f64, lambda: f64, inject: f64, decay: f64, mu: f64, w_diff: f64 }

struct World {
    r: Vec<f64>, w: Vec<f64>, pool1: Vec<f64>, pool2: Vec<f64>, cells: Vec<Cell>,
    rng: SplitMix64, total_repl: u64, p: P,
}

impl World {
    /// init: 0=全通才(1,1), 1=纯专才混合 P1(1,0)/P2(0,1) 各半, 2=纯通才但 μ 测涌现
    fn new(seed: u64, p: P, init: u8) -> World {
        let mut w = World {
            r: vec![0.0; N], w: vec![0.0; N], pool1: vec![0.0; N], pool2: vec![0.0; N],
            cells: vec![Cell { has_r1: true, has_r2: true, p1: 0.0, p2: 0.0, alive: false }; N],
            rng: SplitMix64::new(seed), total_repl: 0, p,
        };
        for z in 0..GRID { for x in 0..GRID {
            if (x + z) % 2 == 0 {
                let i = z * GRID + x;
                w.cells[i].alive = true;
                match init {
                    1 => { // 纯专才：x 偶=P1专(1,0), x 奇=P2专(0,1)
                        w.cells[i].has_r1 = x % 2 == 0;
                        w.cells[i].has_r2 = x % 2 != 0;
                    }
                    _ => { w.cells[i].has_r1 = true; w.cells[i].has_r2 = true; }
                }
                w.cells[i].p1 = p.theta * 0.5;
                w.cells[i].p2 = p.theta * 0.5;
            }
        }}
        w
    }

    #[inline]
    fn nb(&self, x: usize, z: usize) -> [usize; 8] {
        let g = GRID as isize;
        let (xi, zi) = (x as isize, z as isize);
        let dx = [-1isize, 0, 1, -1, 1, -1, 0, 1];
        let dz = [-1isize, -1, -1, 0, 0, 1, 1, 1];
        let mut o = [0usize; 8];
        for k in 0..8 { o[k] = (((zi + dz[k] + g) % g) as usize) * GRID + (((xi + dx[k] + g) % g) as usize); }
        o
    }

    fn tick(&mut self) {
        let mut rng = self.rng;
        for i in 0..N { self.r[i] += self.p.inject; }

        // 代谢：r1 吃 R 产 P1 + W；r2 吃 W 产 P2
        for i in 0..N {
            if !self.cells[i].alive { continue; }
            let c = self.cells[i];
            if !c.has_r1 && !c.has_r2 {
                // 双删：啥也产不了 → 饥饿死亡（不留尸）
                self.cells[i].alive = false;
                self.cells[i].p1 = 0.0; self.cells[i].p2 = 0.0;
                continue;
            }
            if c.has_r1 {
                let u = self.r[i].min(U_MAX);
                self.r[i] -= u;
                let p1 = (u - self.p.c).max(0.0);
                self.cells[i].p1 += p1;
                if c.has_r2 {
                    // 通才：用自己的 W 产 P2
                    let p2 = (u - self.p.c).max(0.0);
                    self.cells[i].p2 += p2;
                } else {
                    // P1专才：W 作为副产物入池
                    self.w[i] += u;
                }
            } else if c.has_r2 {
                // P2专才：吃池里的 W
                let v = self.w[i].min(U_MAX);
                self.w[i] -= v;
                self.cells[i].p2 += (v - self.p.c).max(0.0);
            }
        }

        // W 扩散
        diffuse(&mut self.w, self.p.w_diff);

        // 交叉喂养：P1/P2 分泌入池，补所缺
        for i in 0..N {
            if !self.cells[i].alive { continue; }
            let sec1 = self.cells[i].p1 * self.p.lambda;
            let sec2 = self.cells[i].p2 * self.p.lambda;
            self.cells[i].p1 -= sec1;
            self.cells[i].p2 -= sec2;
            self.pool1[i] += sec1;
            self.pool2[i] += sec2;
        }
        let p1 = self.pool1.clone();
        let p2 = self.pool2.clone();
        self.pool1.fill(0.0);
        self.pool2.fill(0.0);
        for z in 0..GRID { for x in 0..GRID {
            let i = z * GRID + x;
            if !self.cells[i].alive { continue; }
            let nb = self.nb(x, z);
            let mut a1 = p1[i]; let mut a2 = p2[i];
            for &j in &nb { a1 += p1[j]; a2 += p2[j]; }
            if self.cells[i].p1 < self.p.theta {
                let t = (self.p.theta - self.cells[i].p1).min(a1);
                self.cells[i].p1 += t;
            }
            if self.cells[i].p2 < self.p.theta {
                let t = (self.p.theta - self.cells[i].p2).min(a2);
                self.cells[i].p2 += t;
            }
        }}

        // 复制
        for z in 0..GRID { for x in 0..GRID {
            let i = z * GRID + x;
            if !self.cells[i].alive { continue; }
            if self.cells[i].p1 >= self.p.theta && self.cells[i].p2 >= self.p.theta {
                let nb = self.nb(x, z);
                if let Some(&j) = nb.iter().find(|&&j| !self.cells[j].alive) {
                    self.cells[i].p1 -= self.p.theta;
                    self.cells[i].p2 -= self.p.theta;
                    let (mut r1, mut r2) = (self.cells[i].has_r1, self.cells[i].has_r2);
                    if rng.next() < self.p.mu {
                        if rng.next() < 0.5 { r1 = !r1; } else { r2 = !r2; }
                    }
                    self.cells[j] = Cell { has_r1: r1, has_r2: r2, p1: 0.0, p2: 0.0, alive: true };
                    self.total_repl += 1;
                }
            }
        }}

        for i in 0..N {
            if self.cells[i].alive && rng.next() < self.p.decay {
                self.cells[i].alive = false;
                self.cells[i].p1 = 0.0; self.cells[i].p2 = 0.0;
            }
        }
        self.rng = rng;
    }

    fn type_counts(&self) -> (usize, usize, usize, usize) {
        let (mut g, mut a, mut b, mut d) = (0, 0, 0, 0);
        for c in &self.cells { if c.alive {
            match (c.has_r1, c.has_r2) {
                (true, true) => g += 1,
                (true, false) => a += 1,
                (false, true) => b += 1,
                (false, false) => d += 1,
            }
        }}
        (g, a, b, d)
    }
}

fn diffuse(field: &mut Vec<f64>, diff: f64) {
    let old = field.clone();
    let g = GRID as isize;
    for z in 0..GRID { for x in 0..GRID {
        let i = z * GRID + x;
        let (xi, zi) = (x as isize, z as isize);
        let mut sum = old[i];
        for (dx, dz) in [(-1isize,-1isize),(0,-1),(1,-1),(-1,0),(1,0),(-1,1),(0,1),(1,1)] {
            let nx = ((xi + dx + g) % g) as usize;
            let nz = ((zi + dz + g) % g) as usize;
            sum += old[nz * GRID + nx];
        }
        field[i] = old[i] * (1.0 - diff) + (sum / 9.0) * diff;
    }}
}

fn main() {
    let get = |k: &str, d: f64| -> f64 {
        args().position(|a| a == k).and_then(|i| args().nth(i + 1)).and_then(|s| s.parse().ok()).unwrap_or(d)
    };
    let seeds = get("--seeds", 10.0) as u64;
    let ticks = get("--ticks", 30000.0) as u64;
    let p = P {
        c: get("--c", 0.3), theta: get("--theta", 8.0), lambda: get("--lambda", 0.4),
        inject: get("--inject", 1.0), decay: get("--decay", 0.05), mu: get("--mu", 0.005),
        w_diff: get("--w-diff", 0.2),
    };
    println!("chain pilot c={} theta={} lambda={} inject={} decay={} mu={} w_diff={} seeds={} ticks={}",
        p.c, p.theta, p.lambda, p.inject, p.decay, p.mu, p.w_diff, seeds, ticks);

    let mut bimodal = 0;
    let batch = get("--batch", 0.0) as u64; // 0 = 连续注入（无批次）
    let init = if args().any(|a| a == "--mixed") { 1u8 } else { 0u8 };
    for s in 0..seeds {
        let mut w = World::new(s, p, init);
        let trace = std::env::args().any(|a| a == "--trace");
        for t in 0..ticks {
            w.tick();
            if batch > 0 && (t + 1) % batch == 0 {
                // 批次条件：flush 副产物 W + 注入新 R 批次（时间生态位）
                for i in 0..N { w.w[i] = 0.0; w.r[i] += p.inject * 10.0; }
            }
            if trace && (t + 1) % 5000 == 0 {
                let (g, a, b, d) = w.type_counts();
                println!("  [t={}] 通才={} P1专={} P2专={} 双删={}", t + 1, g, a, b, d);
            }
        }
        let (g, a, b, d) = w.type_counts();
        let tot = w.cells.iter().filter(|c| c.alive).count() as f64;
        let is_bimodal = (a as f64 / tot) >= 0.2 && (b as f64 / tot) >= 0.2;
        if is_bimodal { bimodal += 1; }
        println!("  seed {s}: 通才={} P1专={} P2专={} 双删={} 共存={}", g, a, b, d, if is_bimodal { "✓" } else { "✗" });
    }
    println!("双型共存 {bimodal}/{seeds}");
}
