//! 代谢生态个体级 pilot（无聚合、无 fitness 标量、无手植凸性）。
//! 权衡 = 成本泛化 η(s)=1-γ·s·(1-s)；AND 门 p1≥θ∧p2≥θ；交叉喂养 λ 分泌入 8 邻池。
//! 测：E1 专化涌现（通才 μ>0）；E2 适应（μ=0 固定基因型，专才 vs 通才，看存活+复制数）。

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

fn eta(s: f64, gamma: f64) -> f64 { 1.0 - gamma * s * (1.0 - s) }

#[derive(Clone, Copy)]
struct Cell { s: f64, p1: f64, p2: f64, alive: bool }

#[derive(Clone, Copy)]
struct P { gamma: f64, theta: f64, lambda: f64, inject: f64, decay: f64, mu: f64, mu_step: f64, harm: f64 }

struct World {
    r: Vec<f64>, pool1: Vec<f64>, pool2: Vec<f64>, cells: Vec<Cell>,
    rng: SplitMix64, total_repl: u64, p: P,
}

impl World {
    fn new(seed: u64, p: P, init: u8) -> World {
        let mut w = World {
            r: vec![0.0; N], pool1: vec![0.0; N], pool2: vec![0.0; N],
            cells: vec![Cell { s: 0.5, p1: 0.0, p2: 0.0, alive: false }; N],
            rng: SplitMix64::new(seed), total_repl: 0, p,
        };
        for z in 0..GRID { for x in 0..GRID {
            if (x + z) % 2 == 0 {
                let i = z * GRID + x;
                w.cells[i].alive = true;
                w.cells[i].s = match init { 0 => 0.5, _ => if x % 2 == 0 { 0.0 } else { 1.0 } };
                w.cells[i].p1 = w.p.theta * 0.5;
                w.cells[i].p2 = w.p.theta * 0.5;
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
        for k in 0..8 {
            o[k] = (((zi + dz[k] + g) % g) as usize) * GRID + (((xi + dx[k] + g) % g) as usize);
        }
        o
    }

    fn tick(&mut self) {
        let mut rng = self.rng;
        for i in 0..N { self.r[i] += self.p.inject; }

        for i in 0..N {
            if !self.cells[i].alive { continue; }
            let u = self.r[i].min(U_MAX);
            self.r[i] -= u;
            let s = self.cells[i].s;
            let e = eta(s, self.p.gamma);
            let dp1 = u * e * s;
            let dp2 = u * e * (1.0 - s);
            // 脏活假设：产 P2 消耗自身 P1（dirty work 破坏 clean work）
            let dp1_net = dp1 - self.p.harm * dp2;
            self.cells[i].p1 = (self.cells[i].p1 + dp1_net).max(0.0);
            self.cells[i].p2 += dp2;
            self.pool1[i] += dp1 * self.p.lambda;
            self.pool2[i] += dp2 * self.p.lambda;
            self.cells[i].p1 = (self.cells[i].p1 - dp1 * self.p.lambda).max(0.0);
            self.cells[i].p2 -= dp2 * self.p.lambda;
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

        for z in 0..GRID { for x in 0..GRID {
            let i = z * GRID + x;
            if !self.cells[i].alive { continue; }
            if self.cells[i].p1 >= self.p.theta && self.cells[i].p2 >= self.p.theta {
                let nb = self.nb(x, z);
                if let Some(&j) = nb.iter().find(|&&j| !self.cells[j].alive) {
                    self.cells[i].p1 -= self.p.theta;
                    self.cells[i].p2 -= self.p.theta;
                    let mut sc = self.cells[i].s;
                    if rng.next() < self.p.mu {
                        sc = (sc + (rng.next() * 2.0 - 1.0) * self.p.mu_step).clamp(0.0, 1.0);
                    }
                    self.cells[j] = Cell { s: sc, p1: 0.0, p2: 0.0, alive: true };
                    self.total_repl += 1;
                }
            }
        }}

        for i in 0..N {
            if self.cells[i].alive && rng.next() < self.p.decay {
                self.cells[i].alive = false;
                self.cells[i].s = 0.0; self.cells[i].p1 = 0.0; self.cells[i].p2 = 0.0;
            }
        }
        self.rng = rng;
    }

    fn alive(&self) -> usize { self.cells.iter().filter(|c| c.alive).count() }
    fn mean_s(&self) -> f64 {
        self.cells.iter().filter(|c| c.alive).map(|c| c.s).sum::<f64>() / self.alive().max(1) as f64
    }
    fn bimodal(&self) -> bool {
        let mut h = [0usize; 20];
        let mut tot = 0usize;
        for c in &self.cells { if c.alive { h[((c.s * 20.0) as usize).min(19)] += 1; tot += 1; } }
        let lo: usize = h[0..4].iter().sum();
        let hi: usize = h[16..20].iter().sum();
        tot > 0 && (lo as f64) / (tot as f64) >= 0.3 && (hi as f64) / (tot as f64) >= 0.3
    }
}

fn run(seed: u64, ticks: u64, p: P, init: u8, report: u64) -> (bool, u64, f64, usize) {
    let mut w = World::new(seed, p, init);
    let mut ever_bimodal = false;
    for t in 0..ticks {
        w.tick();
        if (t + 1) % report == 0 && w.bimodal() { ever_bimodal = true; }
    }
    (ever_bimodal, w.total_repl, w.mean_s(), w.alive())
}

fn main() {
    let get = |k: &str, d: f64| -> f64 {
        args().position(|a| a == k).and_then(|i| args().nth(i + 1)).and_then(|s| s.parse().ok()).unwrap_or(d)
    };
    let seeds = get("--seeds", 10.0) as u64;
    let ticks = get("--ticks", 20000.0) as u64;
    let report = get("--report-every", 2000.0) as u64;
    let p = P {
        gamma: get("--gamma", 2.0), theta: get("--theta", 8.0), lambda: get("--lambda", 0.4),
        inject: get("--inject", 1.0), decay: get("--decay", 0.02),
        mu: get("--mu", 0.01), mu_step: get("--mu-step", 0.05),
        harm: get("--harm", 0.5),
    };
    println!("pilot gamma={} theta={} lambda={} inject={} decay={} mu={} seeds={} ticks={}", p.gamma, p.theta, p.lambda, p.inject, p.decay, p.mu, seeds, ticks);

    println!("== E1 涌现（通才 μ={}）==", p.mu);
    let mut emerge = 0;
    for s in 0..seeds {
        let (b, _r, ms, _a) = run(s, ticks, p, 0, report);
        if b { emerge += 1; }
        println!("  seed {s}: bimodal={b} mean_s={ms:.3}");
    }
    println!(" 涌现 {emerge}/{seeds}");

    println!("== E2 适应（μ=0 固定基因型，通才 vs 专才）==");
    let p0 = P { mu: 0.0, mu_step: 0.0, ..p };
    let (mut gen_a, mut spec_a) = (0usize, 0usize);
    for s in 0..seeds {
        let (_, rg, _, ag) = run(s, ticks, p0, 0, report);
        let (_, rs, _, as_) = run(s + 1000, ticks, p0, 1, report);
        gen_a += ag; spec_a += as_;
        println!("  seed {s}: 通才 repl={rg} alive={ag} | 专才 repl={rs} alive={as_}");
    }
    println!("  通才 alive 均值={}  专才 alive 均值={}", gen_a as f64 / seeds as f64, spec_a as f64 / seeds as f64);
}
