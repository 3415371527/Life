//! ②形态发生 最小模型：差异粘附 → 细胞分选（Steinberg 1957/1963）。
//!
//! 两类型 A/B，同型粘附 > 异型粘附 → 自发分选成同型团簇。
//! 无全局蓝图、无方向控制——形状由局部粘附能最小化涌现。
//! 测：分选是否发生（同型邻居占比从随机 0.5 → 分选后 >0.8）。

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

fn nb(x: usize, z: usize) -> [usize; 4] {
    let g = GRID as isize;
    let (xi, zi) = (x as isize, z as isize);
    let wrap = |v: isize| (((v % g) + g) % g) as usize;
    [wrap(zi - 1) * GRID + x, z * GRID + wrap(xi + 1), wrap(zi + 1) * GRID + x, z * GRID + wrap(xi - 1)]
}

fn main() {
    let get = |k: &str, d: f64| -> f64 {
        args().position(|a| a == k).and_then(|i| args().nth(i + 1)).and_then(|s| s.parse().ok()).unwrap_or(d)
    };
    let seeds = get("--seeds", 5.0) as u64;
    let steps = get("--steps", 500000.0) as u64;
    let t = get("--temp", 0.1); // 温度（Metropolis），0=纯下坡

    // 类型：0=A, 1=B，50/50 随机
    let mut rng = SplitMix64::new(0);
    let mut grid = vec![0u8; N];
    for i in 0..N { grid[i] = if rng.next() < 0.5 { 0 } else { 1 }; }

    // 粘附能：J(同型)=0, J(异型)=1（同型接触不耗能，异型接触耗能 1）
    let energy = |g: &Vec<u8>| -> f64 {
        let mut e = 0.0;
        for z in 0..GRID { for x in 0..GRID {
            let i = z * GRID + x;
            for &j in &nb(x, z) { if g[i] != g[j] { e += 1.0; } }
        }}
        e / 2.0 // 每对算了两次
    };

    let same_frac = |g: &Vec<u8>| -> f64 {
        let (mut same, mut tot) = (0usize, 0usize);
        for z in 0..GRID { for x in 0..GRID {
            let i = z * GRID + x;
            for &j in &nb(x, z) { tot += 1; if g[i] == g[j] { same += 1; } }
        }}
        same as f64 / tot as f64
    };

    fn local_e(g: &Vec<u8>, idx: usize) -> f64 {
        let (x, z) = (idx % GRID, idx / GRID);
        nb(x, z).iter().map(|&k| (g[idx] != g[k]) as i32 as f64).sum::<f64>()
    }

    let e0 = energy(&grid);
    let f0 = same_frac(&grid);
    println!("sorting 初始：能量={:.0} 同型邻居占比={:.3}", e0, f0);

    for s in 0..seeds {
        let mut rng = SplitMix64::new(s);
        let mut g = grid.clone();
        for _step in 0..steps {
            let i = (rng.next() * N as f64) as usize;
            let (x, z) = (i % GRID, i / GRID);
            let nbs = nb(x, z);
            let j = nbs[(rng.next() * 4.0) as usize];
            if g[i] == g[j] { continue; }
            let b = local_e(&g, i) + local_e(&g, j) - (g[i] != g[j]) as i32 as f64;
            g.swap(i, j);
            let a = local_e(&g, i) + local_e(&g, j) - (g[i] != g[j]) as i32 as f64;
            g.swap(i, j);
            let de = a - b;
            if de <= 0.0 || rng.next() < (-de / t).exp() {
                g.swap(i, j);
            }
        }
        let f1 = same_frac(&g);
        println!("  seed {s}: 分选后同型邻居占比={:.3}", f1);
    }
}
