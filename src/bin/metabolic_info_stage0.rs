//! ③ Stage 0：预测→行动→代谢闭环（第一条决定性实验）。
//!
//! 本文件先实现 **pilot 校准**（预注册 v1.9 §3）：
//!   - 64×64 世界；食物高斯斑块 σ=2.0、|v|=1.2、200 tick 换向、F=G·D、d=环面最短距离；
//!   - forager 1 格/tick，E0=1，c_maint=0.0005，捕获 c_cap·F，移动 c_move；
//!   - 策略：random / noaction / greedy(5×5 当前 F) / cue-AR1(20-tick 滑动平均) / oracle(t+Δ argmax G·D)；
//!   - pilot 9–13 × 3 episodes × 300 tick；18 点网格 c_move×c_cap；字典序第一满足 4 条件。
//! 组织（P1/P2）不参与 pilot：四个策略都不读 P，且 F→P 单向耦合，不影响能量校准；
//! 正式 official 模式（C2 读 P 场）在下一步实现。
//!
//! 跑法：cargo run --release --bin metabolic_info_stage0 -- --mode pilot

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
    fn gauss(&mut self) -> f64 {
        let u1 = self.next().max(1e-12);
        let u2 = self.next();
        (-2.0*u1.ln()).sqrt() * (std::f64::consts::TAU*u2).cos()
    }
}

const GRID: usize = 64;
const SQ: f64 = 64.0;
const SIGMA: f64 = 2.0;
const SPEED: f64 = 1.2;
const DELTA: usize = 20;
const EP_LEN: usize = 300;
const E0: f64 = 1.0;
const C_MAINT: f64 = 0.0005;

fn wrapi(v: isize) -> usize { (((v % GRID as isize) + GRID as isize) % GRID as isize) as usize }
fn wrapf(v: f64) -> f64 { ((v % SQ) + SQ) % SQ }

#[derive(Clone)]
struct Food {
    cx: f64, cy: f64,
    vx: f64, vy: f64,
    sched: Vec<(f64, f64)>, // v at t=0,200,400,...
    d: Vec<f64>,
}

impl Food {
    fn new(seed: u64, ep_len: usize) -> Food {
        let mut rng = SplitMix64::new(seed ^ 0xF00D);
        let dirs = [(SPEED,0.0),(-SPEED,0.0),(0.0,SPEED),(0.0,-SPEED)];
        let mut sched = Vec::new();
        sched.push((SPEED, 0.0)); // t=0 固定
        let mut t = 200;
        while t < ep_len {
            let d = dirs[(rng.next()*4.0) as usize % 4];
            sched.push(d);
            t += 200;
        }
        let (vx,vy) = sched[0];
        Food { cx: 16.0, cy: 32.0, vx, vy, sched, d: vec![1.0; GRID*GRID] }
    }
    fn v_at(&self, t: usize) -> (f64,f64) { self.sched[(t/200).min(self.sched.len()-1)] }
    fn set_tick(&mut self, t: usize) { let (vx,vy)=self.v_at(t); self.vx=vx; self.vy=vy; }
    fn g(&self, x: usize, y: usize) -> f64 {
        let dx = {
            let a = (x as f64 - self.cx).abs();
            a.min(SQ - a)
        };
        let dy = {
            let a = (y as f64 - self.cy).abs();
            a.min(SQ - a)
        };
        (-(dx*dx + dy*dy)/(2.0*SIGMA*SIGMA)).exp()
    }
    fn f(&self, x: usize, y: usize) -> f64 { self.g(x,y) * self.d[y*GRID+x] }
    fn deplete(&mut self, x: usize, y: usize) { self.d[y*GRID+x] *= 0.7; }
    fn regrow(&mut self) { for i in 0..GRID*GRID { self.d[i] += 0.01*(1.0-self.d[i]); } }
    fn advance(&mut self) { self.cx = wrapf(self.cx + self.vx); self.cy = wrapf(self.cy + self.vy); }
    fn future_center(&self, t: usize) -> (f64,f64) {
        let (mut cx, mut cy) = (self.cx, self.cy);
        for j in 0..DELTA {
            let (vx,vy) = self.v_at(t+j);
            cx = wrapf(cx + vx); cy = wrapf(cy + vy);
        }
        (cx,cy)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Policy { Random, NoAction, Greedy, CueAR1, Oracle }

fn step_toward(px: isize, py: isize, tx: isize, ty: isize) -> (isize,isize) {
    let dx = (tx - px).rem_euclid(GRID as isize);
    let dy = (ty - py).rem_euclid(GRID as isize);
    let sx = if dx == 0 {0} else if dx <= GRID as isize/2 {1} else {-1};
    let sy = if dy == 0 {0} else if dy <= GRID as isize/2 {1} else {-1};
    if sx != 0 { (px+sx, py) } else if sy != 0 { (px, py+sy) } else { (px,py) }
}

fn choose(policy: Policy, px: isize, py: isize, food: &Food, t: usize, cue_hist: &[f64], rng: &mut SplitMix64, dst: &mut (isize,isize)) {
    match policy {
        Policy::NoAction => { *dst = (px,py); }
        Policy::Random => {
            let a = (rng.next()*5.0) as usize % 5;
            *dst = match a { 0=>(px,py), 1=>(px,py-1), 2=>(px,py+1), 3=>(px-1,py), _=>(px+1,py) };
        }
        Policy::Greedy => {
            let mut best = f64::NEG_INFINITY; let mut bx=px; let mut by=py;
            for dy in -2isize..=2 { for dx in -2isize..=2 {
                let x = wrapi(px+dx); let y = wrapi(py+dy);
                let f = food.f(x,y);
                if f > best { best=f; bx=x as isize; by=y as isize; }
            }}
            *dst = step_toward(px,py,bx,by);
        }
        Policy::CueAR1 => {
            let n = cue_hist.len().min(20);
            if n == 0 { *dst=(px,py); return; }
            let mut vx=0.0; let mut vy=0.0;
            for &c in &cue_hist[cue_hist.len()-n..] { vx += c; vy += 0.0; }
            // 注意：cue 是二维；下面用成对数组的实现见 choose2
            let _=(vx,vy);
            *dst=(px,py);
        }
        Policy::Oracle => {
            let (fcx,fcy) = food.future_center(t);
            let mut best = f64::NEG_INFINITY; let mut bx=px; let mut by=py;
            for y in 0..GRID { for x in 0..GRID {
                let dx = { let a=(x as f64-fcx).abs(); a.min(SQ-a) };
                let dy = { let a=(y as f64-fcy).abs(); a.min(SQ-a) };
                let g = (-(dx*dx+dy*dy)/(2.0*SIGMA*SIGMA)).exp();
                let val = g * food.d[y*GRID+x];
                if val > best { best=val; bx=x as isize; by=y as isize; }
            }}
            *dst = step_toward(px,py,bx,by);
        }
    }
}

// cue 是二维，单独实现 cue-AR1
fn choose_cue(px: isize, py: isize, cx_hist: &[f64], cy_hist: &[f64]) -> (isize,isize) {
    let n = cx_hist.len().min(20);
    if n == 0 { return (px,py); }
    let mut vx=0.0; let mut vy=0.0;
    for &c in &cx_hist[cx_hist.len()-n..] { vx += c; }
    for &c in &cy_hist[cy_hist.len()-n..] { vy += c; }
    vx /= n as f64; vy /= n as f64;
    if (vx*vx+vy*vy).sqrt() < 0.1 { return (px,py); }
    if vx.abs() >= vy.abs() { (px + if vx>0.0 {1} else {-1}, py) }
    else { (px, py + if vy>0.0 {1} else {-1}) }
}

struct EpResult { surv: f64, net: f64 }

fn run_episode(policy: Policy, seed: u64, c_move: f64, c_cap: f64, ep_len: usize) -> EpResult {
    let mut food = Food::new(seed, ep_len);
    let mut rng = SplitMix64::new(seed ^ 0xC0DE);
    let (mut px, mut py) = (32isize, 32isize);
    let mut e = E0;
    let mut net = 0.0;
    let mut cx_hist: Vec<f64> = Vec::new();
    let mut cy_hist: Vec<f64> = Vec::new();
    let mut surv = ep_len as f64;
    let mut cue_rng = SplitMix64::new(seed ^ 0xBEEF);
    for t in 0..ep_len {
        food.set_tick(t);
        let (vx,vy) = (food.vx, food.vy);
        cx_hist.push(vx + 0.5*cue_rng.gauss());
        cy_hist.push(vy + 0.5*cue_rng.gauss());
        let mut dst = (px,py);
        match policy {
            Policy::CueAR1 => { dst = choose_cue(px,py,&cx_hist,&cy_hist); }
            _ => { choose(policy,px,py,&food,t,&cx_hist,&mut rng,&mut dst); }
        }
        let moved = dst != (px,py);
        if moved { px = dst.0.rem_euclid(GRID as isize); py = dst.1.rem_euclid(GRID as isize); }
        let cost = if moved { c_move } else { 0.0 } + C_MAINT;
        let f = food.f(px as usize, py as usize);
        let gain = c_cap * f;
        e += gain - cost;
        net += gain - cost;
        food.deplete(px as usize, py as usize);
        food.advance();
        food.regrow();
        if e <= 0.0 { surv = t as f64; break; }
    }
    EpResult { surv, net }
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a,b| a.partial_cmp(b).unwrap());
    v[v.len()/2]
}
fn mean(v: &[f64]) -> f64 { v.iter().sum::<f64>()/v.len() as f64 }
fn gate(x: f64, y: f64, rel: f64, floor: f64) -> bool { (y-x) >= (rel*x.abs()).max(floor) }

fn main() {
    let get = |k:&str,d:f64|->f64{ std::env::args().position(|a|a==k).and_then(|i|std::env::args().nth(i+1)).and_then(|s|s.parse().ok()).unwrap_or(d) };
    let ep_len = get("--ep-len", EP_LEN as f64) as usize;
    let seeds: Vec<u64> = (9..=13).collect();
    let episodes_per_seed = 3;
    let c_moves = [0.004,0.005,0.006,0.007,0.008,0.009];
    let c_caps = [0.01,0.02,0.04];
    let mut selected: Option<(f64,f64)> = None;

    println!("=== Stage 0 pilot calibration (pre-registration v1.9) ===");
    println!("seeds=9..13 x {} episodes, ep_len={}, c_maint={}", episodes_per_seed, ep_len, C_MAINT);
    println!("c_move  c_cap  rand_med  oracle_all  oracle_net  greedy_net  cue_net  gate_win  gate_learn");
    for &cm in &c_moves {
        for &cc in &c_caps {
            let mut rand_surv = Vec::new();
            let mut or_surv = Vec::new(); let mut or_net = Vec::new();
            let mut gr_net = Vec::new(); let mut cu_net = Vec::new();
            for &s in &seeds {
                for _ in 0..episodes_per_seed {
                    let r = run_episode(Policy::Random, s, cm, cc, ep_len);
                    rand_surv.push(r.surv);
                    let o = run_episode(Policy::Oracle, s, cm, cc, ep_len);
                    or_surv.push(o.surv); or_net.push(o.net);
                    let g = run_episode(Policy::Greedy, s, cm, cc, ep_len);
                    gr_net.push(g.net);
                    let c = run_episode(Policy::CueAR1, s, cm, cc, ep_len);
                    cu_net.push(c.net);
                }
            }
            let rmed = median(rand_surv);
            let oall = or_surv.iter().all(|&x| (x - ep_len as f64).abs() < 1e-9);
            let om = mean(&or_net); let gm = mean(&gr_net); let cmn = mean(&cu_net);
            let gw = gate(gm, om, 0.20, 0.10);
            let gl = gate(gm, cmn, 0.10, 0.05);
            let band = rmed >= 125.0 && rmed <= 175.0;
            println!("{:.3}   {:.3}   {:.1}      {}        {:.4}      {:.4}     {:.4}   {}       {}",
                cm, cc, rmed, oall, om, gm, cmn, gw, gl);
            if selected.is_none() && band && oall && gw && gl {
                selected = Some((cm,cc));
            }
        }
    }
    match selected {
        Some((cm,cc)) => println!("\nSELECTED c_move={:.3} c_cap={:.3} (first lexicographic satisfying all 4 conditions)", cm, cc),
        None => println!("\nNO GRID POINT SATISFIES ALL 4 CONDITIONS -> Stage 0 VOID (pre-registered)"),
    }
}
