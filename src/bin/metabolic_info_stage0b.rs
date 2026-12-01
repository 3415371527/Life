//! ③ Stage 0b pilot：短命斑块拦截（预注册 v1.6 §1.1/§6 逐字实现）。
//!
//! - 64×64 torus；斑块 T=50,150,250，活跃 [T,T+40)，半径 4，不消耗；
//! - cue 窗 [T−20,T)，q_t=p_k+N(0,3²)；组织输入=patch+cue（pilot 四臂不读 P，组织不跑）；
//! - forager：E0=1，c_maint=0.0005，活跃盘内 gain=c_cap，净能量主指标；
//! - 策略：random / noaction / greedy / cue-AR1(÷n，窗口外继续) / oracle；
//! - pilot 9–13 ×3 episodes=15（ep_seed=s*100+ep）；18 点 c_move×c_cap；
//!   5 条件：随机池化中位∈[125,175]；oracle 15/15=300；gate(贪心,oracle,.20,.10)；
//!   gate(贪心,cue-AR1,.10,.05)；max(mean 贪心,mean cue)>0；字典序第一。
//!
//! 跑法：cargo run --release --bin metabolic_info_stage0b -- --mode pilot

#[derive(Clone, Copy)]
struct SplitMix64(u64);
impl SplitMix64 {
    // 预注册 §1.1：构造器 state=seed+GOLDEN（不是 state=seed）
    fn new(seed: u64) -> Self { SplitMix64(seed.wrapping_add(0x9E3779B97F4A7C15)) }
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z = z ^ (z >> 31);
        (z >> 11) as f64 / (1u64 << 53) as f64
    }
    fn gauss(&mut self) -> f64 {
        let u1 = self.next().max(1e-12);
        let u2 = self.next();
        (-2.0*u1.ln()).sqrt() * (std::f64::consts::TAU*u2).cos()
    }
}

const GRID: usize = 64;
const SQ: f64 = 64.0;
const EP_LEN: usize = 300;
const E0: f64 = 1.0;
const C_MAINT: f64 = 0.0005;
const PATCH_R: f64 = 4.0;
const CUE_SIGMA: f64 = 3.0;
const CUE_LEAD: usize = 20;
const PATCH_LIFE: usize = 40;
const T_PATCH: [usize; 3] = [50, 150, 250];

fn wrapi(v: isize) -> usize { (((v % GRID as isize) + GRID as isize) % GRID as isize) as usize }
fn torus_delta(from: f64, to: f64) -> f64 {
    let mut d = (to - from).rem_euclid(SQ);
    if d > SQ/2.0 { d -= SQ; }
    d
}
fn torus_dist_f(x: f64, x2: f64) -> f64 {
    let mut d = (x - x2).abs().rem_euclid(SQ);
    if d > SQ/2.0 { d = SQ - d; }
    d
}
fn torus_dist_i(a: usize, b: usize) -> f64 {
    let mut d = (a as f64 - b as f64).abs().rem_euclid(SQ);
    if d > SQ/2.0 { d = SQ - d; }
    d
}
fn patch_active(t: usize, k: usize) -> bool { t >= T_PATCH[k] && t < T_PATCH[k] + PATCH_LIFE }
fn in_cue_window(t: usize) -> Option<usize> {
    for k in 0..3 { if t + CUE_LEAD >= T_PATCH[k] && t < T_PATCH[k] { return Some(k); } }
    None
}
fn next_patch_index(t: usize) -> Option<usize> {
    for k in 0..3 { if t < T_PATCH[k] { return Some(k); } }
    None
}

#[derive(Clone, Copy, PartialEq)]
enum Policy { Random, NoAction, Greedy, CueAR1, Oracle }

struct World {
    px: [usize; 3], py: [usize; 3],
    cue_rng: SplitMix64,
    rand_rng: SplitMix64,
}

impl World {
    fn new(ep_seed: u64) -> World {
        let mut rp = SplitMix64::new(ep_seed ^ 0xF00D);
        let mut px = [0usize; 3]; let mut py = [0usize; 3];
        for k in 0..3 {
            px[k] = ((rp.next()*64.0) as usize) % 64;
            py[k] = ((rp.next()*64.0) as usize) % 64;
        }
        World { px, py,
            cue_rng: SplitMix64::new(ep_seed ^ 0xBEEF),
            rand_rng: SplitMix64::new(ep_seed ^ 0x5EED) }
    }
    fn cue_sample(&mut self, k: usize) -> (f64,f64) {
        let mut q = [0.0f64; 2];
        for (a, p) in [(0usize, self.px[k]), (1, self.py[k])] {
            let u1 = self.cue_rng.next().max(1e-12);
            let u2 = self.cue_rng.next();
            let z = (-2.0*u1.ln()).sqrt() * (std::f64::consts::TAU*u2).cos();
            q[a] = p as f64 + CUE_SIGMA*z;
        }
        (q[0], q[1])
    }
    fn rand_action(&mut self) -> usize { ((5.0*self.rand_rng.next()) as usize).min(4) }
}

fn move_dominant(pos: (usize,usize), target: (f64,f64)) -> (usize,usize) {
    let dx = torus_delta(pos.0 as f64, target.0);
    let dy = torus_delta(pos.1 as f64, target.1);
    if dx == 0.0 && dy == 0.0 { return pos; }
    if dx.abs() >= dy.abs() { (wrapi(pos.0 as isize + if dx > 0.0 {1} else {-1}), pos.1) }
    else { (pos.0, wrapi(pos.1 as isize + if dy > 0.0 {1} else {-1})) }
}

fn choose(policy: Policy, pos: (usize,usize), t: usize, w: &mut World, qhat: Option<(f64,f64)>) -> (usize,usize) {
    match policy {
        Policy::NoAction => pos,
        Policy::Random => {
            let a = w.rand_action();
            match a { 0=>pos, 1=>(pos.0, wrapi(pos.1 as isize - 1)), 2=>(pos.0, wrapi(pos.1 as isize + 1)),
                      3=>(wrapi(pos.0 as isize - 1), pos.1), _=>(wrapi(pos.0 as isize + 1), pos.1) }
        }
        Policy::Greedy => {
            for k in 0..3 {
                if patch_active(t,k) { return move_dominant(pos, (w.px[k] as f64, w.py[k] as f64)); }
            }
            pos
        }
        Policy::CueAR1 => {
            match qhat {
                Some(q) => {
                    let dx = torus_dist_f(pos.0 as f64, q.0);
                    if dx <= 1.0 { pos } else { move_dominant(pos, (q.0, pos.1 as f64)) }
                }
                None => pos,
            }
        }
        Policy::Oracle => {
            for k in 0..3 {
                if patch_active(t,k) { return move_dominant(pos, (w.px[k] as f64, w.py[k] as f64)); }
            }
            if let Some(k) = in_cue_window(t) { return move_dominant(pos, (w.px[k] as f64, w.py[k] as f64)); }
            pos
        }
    }
}

struct EpResult { surv: f64, net: f64 }

fn run_episode(policy: Policy, ep_seed: u64, c_move: f64, c_cap: f64) -> EpResult {
    let mut w = World::new(ep_seed);
    let mut pos = (32usize, 32usize);
    let mut e = E0; let mut net = 0.0; let mut surv = EP_LEN as f64;
    let mut cur_window: Option<usize> = None;
    let mut samples: Vec<(f64,f64)> = Vec::new();
    for t in 0..EP_LEN {
        if let Some(k) = in_cue_window(t) {
            if cur_window != Some(k) { cur_window = Some(k); samples.clear(); }
            let q = w.cue_sample(k);
            samples.push(q);
        }
        let qhat = if samples.is_empty() { None } else {
            let n = samples.len() as f64;
            Some((samples.iter().map(|q| q.0).sum::<f64>()/n, samples.iter().map(|q| q.1).sum::<f64>()/n))
        };
        let dst = choose(policy, pos, t, &mut w, qhat);
        let moved = dst != pos;
        if moved { pos = dst; }
        let cost = if moved { c_move } else { 0.0 } + C_MAINT;
        let mut gain = 0.0;
        for k in 0..3 {
            if patch_active(t,k) {
                let d = (torus_dist_i(pos.0, w.px[k]).powi(2) + torus_dist_i(pos.1, w.py[k]).powi(2)).sqrt();
                if d <= PATCH_R { gain = c_cap; }
            }
        }
        e += gain - cost;
        net += gain - cost;
        if e <= 0.0 { surv = t as f64; break; }
    }
    EpResult { surv, net }
}

fn median(mut v: Vec<f64>) -> f64 { v.sort_by(|a,b| a.partial_cmp(b).unwrap()); v[v.len()/2] }
fn mean(v: &[f64]) -> f64 { v.iter().sum::<f64>()/v.len() as f64 }
fn gate(x: f64, y: f64, rel: f64, floor: f64) -> bool { (y-x) >= (rel*x.abs()).max(floor) }

fn main() {
    let get = |k:&str,d:f64|->f64{ std::env::args().position(|a|a==k).and_then(|i|std::env::args().nth(i+1)).and_then(|s|s.parse().ok()).unwrap_or(d) };
    let ep_len = get("--ep-len", EP_LEN as f64) as usize;
    if ep_len != EP_LEN { eprintln!("warning: ep_len != 300; pilot pre-registration fixed 300"); }
    let seeds: Vec<u64> = (9..=13).collect();
    let eps_per_seed = 3usize;
    let c_moves = [0.004,0.005,0.006,0.007,0.008,0.009];
    let c_caps = [0.01,0.02,0.04];
    let mut selected: Option<(f64,f64)> = None;

    println!("=== Stage 0b pilot (pre-registration v1.6) ===");
    println!("seeds 9..13 x {} episodes; ep_seed=s*100+ep; ep_len={}, c_maint={}", eps_per_seed, ep_len, C_MAINT);
    println!("c_move  c_cap  rand_med  oracle_all  oracle_net  greedy_net  cue_net   gate_win  5th   6th   margin");
    for &cm in &c_moves {
        for &cc in &c_caps {
            let mut rand_surv = Vec::new(); let mut rand_net = Vec::new();
            let mut or_surv = Vec::new(); let mut or_net = Vec::new();
            let mut gr_net = Vec::new(); let mut cu_net = Vec::new();
            let mut no_net = Vec::new();
            for &s in &seeds {
                for ep in 0..eps_per_seed {
                    let es = s*100 + ep as u64;
                    let r = run_episode(Policy::Random, es, cm, cc);
                    rand_surv.push(r.surv); rand_net.push(r.net);
                    let o = run_episode(Policy::Oracle, es, cm, cc);
                    or_surv.push(o.surv); or_net.push(o.net);
                    let g = run_episode(Policy::Greedy, es, cm, cc);
                    gr_net.push(g.net);
                    let c = run_episode(Policy::CueAR1, es, cm, cc);
                    cu_net.push(c.net);
                    let n = run_episode(Policy::NoAction, es, cm, cc);
                    no_net.push(n.net);
                }
            }
            let rmed = median(rand_surv);
            let oall = or_surv.iter().all(|&x| (x - ep_len as f64).abs() < 1e-9);
            let om = mean(&or_net); let gm = mean(&gr_net); let cmn = mean(&cu_net);
            let nom = mean(&no_net); let rnm = mean(&rand_net);
            let gw = gate(gm, om, 0.20, 0.10);
            let fifth = gm.max(cmn) > 0.0;
            let sixth = gm.max(nom).max(rnm) > 0.0;
            let margin = gate(cmn, om, 0.10, 0.05);
            let band = rmed >= 125.0 && rmed <= 175.0;
            println!("{:.3}   {:.3}   {:.1}      {}        {:.4}      {:.4}     {:.4}   {}       {}      {}      {}",
                cm, cc, rmed, oall, om, gm, cmn, gw, fifth, sixth, margin);
            if selected.is_none() && band && oall && gw && fifth && sixth && margin {
                selected = Some((cm,cc));
            }
        }
    }
    match selected {
        Some((cm,cc)) => println!("\nSELECTED c_move={:.3} c_cap={:.3} (first lexicographic satisfying all 6 conditions)", cm, cc),
        None => println!("\nNO GRID POINT SATISFIES ALL 6 CONDITIONS -> Stage 0b VOID (pre-registered)"),
    }
}
