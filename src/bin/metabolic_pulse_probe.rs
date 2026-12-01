//! 开机非线性前的校准探针（不是正式实验）。
//!
//! 目的：找出「基流 + 稀疏瞬态脉冲」输入下：
//!   ① 组织是否存活/稳定（alive 前后半程不漂移）；
//!   ② 消费饱和（累积 r > 2.0）是否真的被触发（饱和事件率 > 0）；
//!   ③ 复制阈值事件率。
//! 正式实验用 `metabolic_capacity_hd --mode pulse ...`。
//!
//! 跑法示例：
//!   cargo run --release --bin metabolic_pulse_probe -- --base 0.3 --amp 3 --p 0.05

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

#[derive(Clone, Copy)]
struct Cell { has_r1: bool, has_r2: bool, alive: bool }

struct World {
    r: Vec<f64>, p1: Vec<f64>, p2: Vec<f64>, cells: Vec<Cell>, rng: SplitMix64,
    // 计数
    sat_events: u64, copy_events: u64, consume_sum: f64, cell_ticks: u64, max_r: f64,
}

fn diffuse(f: &mut Vec<f64>, diff: f64) {
    let old = f.clone();
    let g = GRID as isize;
    for z in 0..GRID { for x in 0..GRID {
        let i = z * GRID + x;
        let (xi, zi) = (x as isize, z as isize);
        let mut s = old[i];
        for (dx, dz) in [(-1isize,0),(1,0),(0,-1),(0,1)] {
            let nx = (((xi+dx)%g+g)%g) as usize; let nz = (((zi+dz)%g+g)%g) as usize;
            s += old[nz*GRID+nx];
        }
        f[i] = old[i]*(1.0-diff) + (s/5.0)*diff;
    }}
}

impl World {
    fn new(seed: u64) -> World {
        let mut w = World {
            r: vec![0.0; N], p1: vec![0.0; N], p2: vec![0.0; N],
            cells: vec![Cell { has_r1: true, has_r2: true, alive: false }; N],
            rng: SplitMix64::new(seed),
            sat_events: 0, copy_events: 0, consume_sum: 0.0, cell_ticks: 0, max_r: 0.0,
        };
        for z in 0..GRID { for x in 0..GRID {
            if (x+z)%2==0 { w.cells[z*GRID+x].alive = true; w.p1[z*GRID+x] = 3.0; w.p2[z*GRID+x] = 3.0; }
        }}
        w
    }
    fn alive(&self) -> usize { self.cells.iter().filter(|c| c.alive).count() }
    fn tick(&mut self, r_t: f64) {
        let mut rng = self.rng;
        for i in 0..N { self.r[i] += r_t; }
        for i in 0..N {
            if !self.cells[i].alive { continue; }
            let c = self.cells[i];
            if !c.has_r1 && !c.has_r2 { self.cells[i].alive = false; continue; }
            self.cell_ticks += 1;
            if self.r[i] > 2.0 { self.sat_events += 1; }
            if self.r[i] > self.max_r { self.max_r = self.r[i]; }
            let u = self.r[i].min(2.0);
            self.consume_sum += u;
            self.r[i] -= u;
            match (c.has_r1, c.has_r2) {
                (true, true) => { self.p1[i] += u*0.5; self.p2[i] += u*0.5; }
                (true, false) => { self.p1[i] += u; }
                (false, true) => { self.p2[i] += u; }
                (false, false) => {}
            }
        }
        diffuse(&mut self.p1, 0.05);
        diffuse(&mut self.p2, 0.05);
        for z in 0..GRID { for x in 0..GRID {
            let i = z*GRID+x;
            if !self.cells[i].alive { continue; }
            if self.p1[i] >= 3.0 && self.p2[i] >= 3.0 {
                let g = GRID as isize; let (xi,zi)=(x as isize,z as isize);
                let mut tgt = None;
                for (dx,dz) in [(-1isize,0),(1,0),(0,-1),(0,1)] {
                    let nx=(((xi+dx)%g+g)%g) as usize; let nz=(((zi+dz)%g+g)%g) as usize;
                    if !self.cells[nz*GRID+nx].alive { tgt=Some(nz*GRID+nx); break; }
                }
                if let Some(j)=tgt {
                    self.p1[i]-=3.0; self.p2[i]-=3.0;
                    self.copy_events += 1;
                    let (mut r1,mut r2)=(self.cells[i].has_r1,self.cells[i].has_r2);
                    if rng.next()<0.005 { if rng.next()<0.5 { r1=!r1; } else { r2=!r2; } }
                    self.cells[j]=Cell{has_r1:r1,has_r2:r2,alive:true};
                }
            }
        }}
        for i in 0..N { if self.cells[i].alive && rng.next()<0.05 { self.cells[i].alive=false; } }
        for i in 0..N { self.p1[i]*=0.95; self.p2[i]*=0.95; }
        self.rng = rng;
    }
}

fn main() {
    let get = |k: &str, d: f64| -> f64 {
        std::env::args().position(|a| a==k).and_then(|i| std::env::args().nth(i+1)).and_then(|s| s.parse().ok()).unwrap_or(d)
    };
    let base = get("--base", 0.3);
    let amp = get("--amp", 3.0);
    let p = get("--p", 0.05);
    let ticks = get("--ticks", 12000.0) as usize;
    let seed = get("--seed", 7.0) as u64;

    let mut irng = SplitMix64::new(12345 ^ seed);
    let mut w = World::new(seed);
    let mut alive_hist: Vec<usize> = Vec::new();
    let mut copy_hist: Vec<u64> = Vec::new();
    let mut sat_hist: Vec<u64> = Vec::new();
    let mut pulse_count = 0usize;
    let mut checkpoints: Vec<(usize, usize)> = Vec::new();
    for t in 0..ticks {
        let s = if irng.next() < p { 1.0 } else { 0.0 };
        if s > 0.5 { pulse_count += 1; }
        let r_t = base + amp * s;
        let c0 = w.copy_events; let s0 = w.sat_events;
        w.tick(r_t);
        if t % 2000 == 0 { checkpoints.push((t, w.alive())); }
        if t % 100 == 0 {
            alive_hist.push(w.alive());
            copy_hist.push(w.copy_events - c0);
            sat_hist.push(w.sat_events - s0);
        }
    }
    println!("checkpoints(alive): {:?}", checkpoints);
    let half = alive_hist.len() / 2;
    let m = |v: &[usize]| v.iter().sum::<usize>() as f64 / v.len() as f64;
    let mu = |v: &[u64]| v.iter().sum::<u64>() as f64 / v.len() as f64;
    println!("base={} amp={} p={} ticks={} seed={} pulse_rate={:.3} pulse_amp_total={:.2}",
        base, amp, p, ticks, seed, pulse_count as f64 / ticks as f64, base+amp);
    println!("alive: first_half={:.1} second_half={:.1} end={}", m(&alive_hist[..half]), m(&alive_hist[half..]), w.alive());
    println!("copy/tick_100: first={:.1} second={:.1}", mu(&copy_hist[..half]) / 100.0, mu(&copy_hist[half..]) / 100.0);
    let sf = if w.cell_ticks > 0 { w.sat_events as f64 / w.cell_ticks as f64 } else { 0.0 };
    println!("sat_events={} sat_frac(cell-ticks)={:.4} max_r={:.2} consume_mean={:.3}",
        w.sat_events, sf, w.max_r, w.consume_sum / w.cell_ticks.max(1) as f64);
    println!("P1_total={:.1} P2_total={:.1}", w.p1.iter().sum::<f64>(), w.p2.iter().sum::<f64>());
}
