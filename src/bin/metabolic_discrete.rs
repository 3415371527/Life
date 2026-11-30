//! 代谢生态离散反应模型（Meijer frozen accident）：攻 E1 非手植涌现。
//!
//! 机制（对应 Meijer 2020「frozen metabolic accident」）：
//! - 基因组 = 2 个反应标志位 (has_p1, has_p2)，各 0/1。
//! - 生产：细胞耗 R 速率 u，付「反应维护成本」c×反应数，余下均分给所拥有的反应。
//!   - 通才(1,1)：P1=P2=(u-2c)/2
//!   - P1专才(1,0)：P1=u-c, P2=0
//!   - P2专才(0,1)：P2=u-c, P1=0
//!   专才严格比通才更产出自己的产品（u-c > (u-2c)/2），但缺另一产品→靠交叉喂养。
//! - 突变：删除/添加一个反应（位翻转）——离散一步，若交叉喂养高效则删除是**中性**的
//!   （邻居的副产物本来就在），不是「不平衡变差」。
//! - AND 门 + 交叉喂养 + 无聚合，同 continuous 版。
//!
//! 测：从通才(1,1)出发，μ>0，是否自发涌现 (1,0) 与 (0,1) 双型共存？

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
struct Cell { has_p1: bool, has_p2: bool, p1: f64, p2: f64, alive: bool }

#[derive(Clone, Copy)]
struct P { c: f64, theta: f64, lambda: f64, inject: f64, decay: f64, mu: f64 }

struct World {
    r: Vec<f64>, pool1: Vec<f64>, pool2: Vec<f64>, cells: Vec<Cell>,
    rng: SplitMix64, total_repl: u64, p: P,
}

impl World {
    fn new(seed: u64, p: P) -> World {
        let mut w = World {
            r: vec![0.0; N], pool1: vec![0.0; N], pool2: vec![0.0; N],
            cells: vec![Cell { has_p1: true, has_p2: true, p1: 0.0, p2: 0.0, alive: false }; N],
            rng: SplitMix64::new(seed), total_repl: 0, p,
        };
        for z in 0..GRID { for x in 0..GRID {
            if (x + z) % 2 == 0 {
                let i = z * GRID + x;
                w.cells[i].alive = true;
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

        for i in 0..N {
            if !self.cells[i].alive { continue; }
            let u = self.r[i].min(U_MAX);
            self.r[i] -= u;
            let n = self.cells[i].has_p1 as u32 + self.cells[i].has_p2 as u32;
            if n == 0 { continue; } // 双删：啥也不产，饿死
            let per = (u - self.p.c * n as f64).max(0.0) / n as f64;
            let dp1 = if self.cells[i].has_p1 { per } else { 0.0 };
            let dp2 = if self.cells[i].has_p2 { per } else { 0.0 };
            self.cells[i].p1 += dp1;
            self.cells[i].p2 += dp2;
            self.pool1[i] += dp1 * self.p.lambda;
            self.pool2[i] += dp2 * self.p.lambda;
            self.cells[i].p1 -= dp1 * self.p.lambda;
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
                    let (mut hp1, mut hp2) = (self.cells[i].has_p1, self.cells[i].has_p2);
                    if rng.next() < self.p.mu {
                        // 反应删除/添加：随机翻转一个位
                        if rng.next() < 0.5 { hp1 = !hp1; } else { hp2 = !hp2; }
                    }
                    self.cells[j] = Cell { has_p1: hp1, has_p2: hp2, p1: 0.0, p2: 0.0, alive: true };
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

    fn alive(&self) -> usize { self.cells.iter().filter(|c| c.alive).count() }
    fn type_counts(&self) -> (usize, usize, usize, usize) {
        // (通才11, 专才10, 专才01, 双删00)
        let (mut a, mut b, mut c2, mut d) = (0, 0, 0, 0);
        for c in &self.cells { if c.alive {
            match (c.has_p1, c.has_p2) {
                (true, true) => a += 1,
                (true, false) => b += 1,
                (false, true) => c2 += 1,
                (false, false) => d += 1,
            }
        }}
        (a, b, c2, d)
    }
}

fn main() {
    let get = |k: &str, d: f64| -> f64 {
        args().position(|a| a == k).and_then(|i| args().nth(i + 1)).and_then(|s| s.parse().ok()).unwrap_or(d)
    };
    let seeds = get("--seeds", 10.0) as u64;
    let ticks = get("--ticks", 30000.0) as u64;
    let p = P {
        c: get("--c", 0.5), theta: get("--theta", 8.0), lambda: get("--lambda", 0.4),
        inject: get("--inject", 1.0), decay: get("--decay", 0.05), mu: get("--mu", 0.005),
    };
    println!("discrete pilot c={} theta={} lambda={} inject={} decay={} mu={} seeds={} ticks={}",
        p.c, p.theta, p.lambda, p.inject, p.decay, p.mu, seeds, ticks);

    // 涌现：从通才(1,1)出发，测是否自发出现 (1,0) 与 (0,1) 双型共存
    let mut bimodal = 0;
    for s in 0..seeds {
        let mut w = World::new(s, p);
        for _ in 0..ticks { w.tick(); }
        let (g, s10, s01, d00) = w.type_counts();
        let tot = w.alive() as f64;
        let is_bimodal = (s10 as f64 / tot) >= 0.2 && (s01 as f64 / tot) >= 0.2;
        if is_bimodal { bimodal += 1; }
        println!("  seed {s}: 通才={} 专10={} 专01={} 双删={} 共存={}",
            g, s10, s01, d00, if is_bimodal { "✓" } else { "✗" });
    }
    println!("双型共存 {bimodal}/{seeds}");
}
