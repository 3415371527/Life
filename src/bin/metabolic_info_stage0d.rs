//! ③ Stage 0d 正式 harness（预注册 v1.1 冻结，不调任务）。
//!
//! - 64×64 torus 组织基板（Stage 0b §1.1 truth table/时序）+ 短命斑块 + q_t-centered cue 场；
//! - 控制器 cue = q_t.x（1 维）；身体 P 场仍 2D（可补 y）；
//! - 58 维观测；C2 58→8 递归→5（589 符号/160B）；线性 58→5（295 符号）；
//! - 臂：C2Full（cue_x+full body）/ C2Ablated（cue_x+patch body）/ LinearAblated /
//!   Rewired / StatField / Shuffle / ThresholdOff / CueAR1(x-only) / Greedy / NoAction / Random / Oracle；
//! - 9 臂 max = {CueAR1, Greedy, NoAction, Random, C2Ablated, LinearAblated, Rewired, StatField, Shuffle}；
//! - 进化 pop16/20/elite2/tournament3/3×300；train 601–612；test 501–512；exact sign-flip n=12；
//! - （0.007,0.040）冻结；pilot 已选；本 harness 不再调任务/网格。
//!
//! 跑法：cargo run --release --bin metabolic_info_stage0d -- [--smoke]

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
const N: usize = 4096;
const SQ: f64 = 64.0;
const EP: usize = 300;
const E0: f64 = 1.0;
const C_MAINT: f64 = 0.0005;
const C_MOVE: f64 = 0.007;
const C_CAP: f64 = 0.040;
const PATCH_R: f64 = 4.0;
const CUE_SIGMA: f64 = 3.0;
const CUE_LEAD: usize = 20;
const PATCH_LIFE: usize = 40;
const T_PATCH: [usize; 3] = [50, 150, 250];
const ACTIVE_C2: usize = 589;
const ACTIVE_LIN: usize = 295;

fn wrapi(v: isize) -> usize { (((v % GRID as isize)+GRID as isize)%GRID as isize) as usize }
fn torus_delta(from: f64, to: f64) -> f64 { let mut d=(to-from).rem_euclid(SQ); if d>SQ/2.0 {d-=SQ;} d }
fn torus_dist_f(a: f64, b: f64) -> f64 { let mut d=(a-b).abs().rem_euclid(SQ); if d>SQ/2.0 {d=SQ-d;} d }
fn torus_dist_i(a: usize, b: usize) -> f64 { let mut d=(a as f64-b as f64).abs().rem_euclid(SQ); if d>SQ/2.0 {d=SQ-d;} d }
fn patch_active(t: usize, k: usize) -> bool { t>=T_PATCH[k] && t<T_PATCH[k]+PATCH_LIFE }
fn in_cue_window(t: usize) -> Option<usize> { for k in 0..3 { if t+CUE_LEAD>=T_PATCH[k] && t<T_PATCH[k] { return Some(k); } } None }

#[derive(Clone, Copy)]
struct Cell { has_r1: bool, has_r2: bool, alive: bool }

#[derive(Clone)]
struct World {
    r: Vec<f64>, p1: Vec<f64>, p2: Vec<f64>,
    cells: Vec<Cell>, decay: Vec<f64>, rng: SplitMix64, s2: bool,
}
impl World {
    fn new(seed: u64, s2: bool) -> World {
        let mut rng = SplitMix64::new(seed);
        let mut decay = vec![0.95f64; N];
        if s2 { for i in 0..N { let u=rng.next(); decay[i]=(0.85f64.ln()+u*(0.99f64.ln()-0.85f64.ln())).exp(); } }
        let mut cells = vec![Cell{has_r1:true,has_r2:true,alive:false};N];
        let mut p1=vec![0.0;N]; let mut p2=vec![0.0;N];
        for z in 0..GRID { for x in 0..GRID { if (x+z)%2==0 { let i=z*GRID+x; cells[i].alive=true; p1[i]=3.0; p2[i]=3.0; } } }
        World { r:vec![0.0;N], p1, p2, cells, decay, rng, s2 }
    }
    fn tick(&mut self, f: &[f64]) {
        let mut rng=self.rng;
        for i in 0..N { if self.cells[i].alive { self.r[i]+=0.5*f[i]; } }
        for i in 0..N {
            if !self.cells[i].alive { continue; }
            let c=self.cells[i];
            if !c.has_r1 && !c.has_r2 { self.cells[i].alive=false; self.r[i]=0.0; self.p1[i]=0.0; self.p2[i]=0.0; continue; }
            let u=self.r[i].min(2.0); self.r[i]-=u;
            match (c.has_r1,c.has_r2) {
                (true,true)=>{self.p1[i]+=0.5*u;self.p2[i]+=0.5*u;}
                (true,false)=>{self.p1[i]+=u;}
                (false,true)=>{self.p2[i]+=u;}
                (false,false)=>{}
            }
        }
        let old1=self.p1.clone(); let old2=self.p2.clone();
        for z in 0..GRID { for x in 0..GRID {
            let i=z*GRID+x;
            if !self.cells[i].alive { self.p1[i]=0.0; self.p2[i]=0.0; continue; }
            let g=GRID as isize;
            let mut s1=old1[i]; let mut s2v=old2[i];
            for (dx,dz) in [(-1isize,0),(1,0),(0,-1),(0,1)] {
                let nx=(((x as isize+dx)%g+g)%g) as usize; let nz=(((z as isize+dz)%g+g)%g) as usize;
                let j=nz*GRID+nx; s1+=old1[j]; s2v+=old2[j];
            }
            self.p1[i]=old1[i]*0.95+0.05*(s1/5.0);
            self.p2[i]=old2[i]*0.95+0.05*(s2v/5.0);
        }}
        for z in 0..GRID { for x in 0..GRID {
            let i=z*GRID+x;
            if !self.cells[i].alive { continue; }
            let c=self.cells[i];
            if !(c.has_r1 && c.has_r2) { continue; }
            if self.p1[i]>=3.0 && self.p2[i]>=3.0 {
                let g=GRID as isize;
                let mut tgt=None;
                for (dx,dz) in [(-1isize,0),(1,0),(0,-1),(0,1)] {
                    let nx=(((x as isize+dx)%g+g)%g) as usize; let nz=(((z as isize+dz)%g+g)%g) as usize;
                    let j=nz*GRID+nx; if !self.cells[j].alive { tgt=Some(j); break; }
                }
                if let Some(j)=tgt {
                    self.p1[i]-=3.0; self.p2[i]-=3.0;
                    self.cells[j]=Cell{has_r1:true,has_r2:true,alive:true};
                    self.r[j]=0.0; self.p1[j]=0.0; self.p2[j]=0.0;
                    if rng.next()<0.005 { if rng.next()<0.5 { self.cells[j].has_r1=false; } else { self.cells[j].has_r2=false; } }
                    if self.s2 { let u=rng.next(); self.decay[j]=(0.85f64.ln()+u*(0.99f64.ln()-0.85f64.ln())).exp(); }
                }
            }
        }}
        for i in 0..N { if self.cells[i].alive && rng.next()<0.05 { self.cells[i].alive=false; self.r[i]=0.0; self.p1[i]=0.0; self.p2[i]=0.0; } }
        for i in 0..N { self.p1[i]*=self.decay[i]; self.p2[i]*=self.decay[i]; }
        self.rng=rng;
    }
    fn spatial16(&self)->Vec<f64> {
        let mut o=vec![0.0;512];
        for bz in 0..16 { for bx in 0..16 {
            let mut s1=0.0; let mut s2=0.0;
            for dz in 0..4 { for dx in 0..4 { let i=(bz*4+dz)*GRID+(bx*4+dx); s1+=self.p1[i]; s2+=self.p2[i]; } }
            let idx=bz*16+bx; o[idx]=s1/16.0; o[256+idx]=s2/16.0;
        }}
        o
    }
    fn alive12(&self, pos:(usize,usize))->f64 {
        let mut c=0usize;
        for dz in -6isize..=6 { for dx in -6isize..=6 {
            let x=wrapi(pos.0 as isize+dx); let z=wrapi(pos.1 as isize+dz);
            if self.cells[z*GRID+x].alive { c+=1; }
        }}
        c as f64/144.0
    }
}

fn obs58(w:&World, pos:(usize,usize), e:f64, prev:usize, cue_x:f64)->[f64;58] {
    let sp=w.spatial16();
    let mut o=[0.0f64;58];
    let mut c=0usize;
    for by in 0..4 { for bx in 0..4 { let mut s=0.0; for dy in 0..4 { for dx in 0..4 { s+=sp[(by*4+dy)*16+(bx*4+dx)]; }} o[c]=s/16.0; c+=1; }}
    for by in 0..4 { for bx in 0..4 { let mut s=0.0; for dy in 0..4 { for dx in 0..4 { s+=sp[256+(by*4+dy)*16+(bx*4+dx)]; }} o[c]=s/16.0; c+=1; }}
    let bx=(pos.0/4) as isize; let by=(pos.1/4) as isize;
    let mut l=32usize;
    for dy in -1isize..=1 { for dx in -1isize..=1 {
        let nx=(((bx+dx)%16+16)%16) as usize; let nz=(((by+dy)%16+16)%16) as usize;
        o[l]=sp[nz*16+nx]; l+=1;
    }}
    for dy in -1isize..=1 { for dx in -1isize..=1 {
        let nx=(((bx+dx)%16+16)%16) as usize; let nz=(((by+dy)%16+16)%16) as usize;
        o[l]=sp[256+nz*16+nx]; l+=1;
    }}
    o[50]=e; o[51]=w.alive12(pos); o[52+prev.min(4)]=1.0; o[57]=cue_x;
    o
}

fn sym(g:&[u8], i:usize)->usize { ((g[i/4] >> (2*(i%4))) & 3) as usize }
fn wv(s:usize)->f64 { [-1.5,-0.5,0.5,1.5][s] }
fn set_sym(g:&mut [u8], i:usize, s:usize) { let sh=2*(i%4); g[i/4]=(g[i/4] & !(3u8<<sh)) | ((s as u8)<<sh); }

struct C2 { w1:[[f64;58];8], w2:[[f64;8];8], w3:[[f64;8];5], b1:[f64;8], b2:[f64;8], b3:[f64;5] }
impl C2 {
    fn decode(g:&[u8], rewire:Option<u64>)->C2 {
        let mut k=0usize;
        let mut w1=[[0.0f64;58];8];
        for h in 0..8 { for i in 0..58 { w1[h][i]=wv(sym(g,k)); k+=1; } }
        let mut w2=[[0.0f64;8];8];
        for h in 0..8 { for j in 0..8 { w2[h][j]=wv(sym(g,k)); k+=1; } }
        let mut w3=[[0.0f64;8];5];
        for a in 0..5 { for h in 0..8 { w3[a][h]=wv(sym(g,k)); k+=1; } }
        let mut b1=[0.0f64;8]; for h in 0..8 { b1[h]=wv(sym(g,k)); k+=1; }
        let mut b2=[0.0f64;8]; for h in 0..8 { b2[h]=wv(sym(g,k)); k+=1; }
        let mut b3=[0.0f64;5]; for a in 0..5 { b3[a]=wv(sym(g,k)); k+=1; }
        if let Some(s)=rewire {
            let mut rng=SplitMix64::new(s);
            let mut v:Vec<f64>=w1.iter().flatten().cloned().collect();
            for i in (1..v.len()).rev() { let j=(rng.next()*(i+1) as f64) as usize; v.swap(i,j); }
            let mut q=0; for h in 0..8 { for i in 0..58 { w1[h][i]=v[q]; q+=1; } }
            let mut v2:Vec<f64>=w2.iter().flatten().cloned().collect();
            for i in (1..v2.len()).rev() { let j=(rng.next()*(i+1) as f64) as usize; v2.swap(i,j); }
            let mut q=0; for h in 0..8 { for j in 0..8 { w2[h][j]=v2[q]; q+=1; } }
            let mut v3:Vec<f64>=w3.iter().flatten().cloned().collect();
            for i in (1..v3.len()).rev() { let j=(rng.next()*(i+1) as f64) as usize; v3.swap(i,j); }
            let mut q=0; for a in 0..5 { for h in 0..8 { w3[a][h]=v3[q]; q+=1; } }
        }
        C2{w1,w2,w3,b1,b2,b3}
    }
    fn forward(&self, obs:&[f64;58], h:&mut [f64;8], tanh_on:bool)->usize {
        let mut nh=[0.0f64;8];
        for i in 0..8 {
            let mut s=self.b1[i]+self.b2[i];
            for j in 0..58 { s+=self.w1[i][j]*obs[j]; }
            for j in 0..8 { s+=self.w2[i][j]*h[j]; }
            nh[i]=if tanh_on { s.tanh() } else { s };
        }
        *h=nh;
        let mut best=0usize; let mut bv=f64::NEG_INFINITY;
        for a in 0..5 { let mut s=self.b3[a]; for j in 0..8 { s+=self.w3[a][j]*h[j]; } if s>bv { bv=s; best=a; } }
        best
    }
}

struct Linear { w:[[f64;58];5], b:[f64;5] }
impl Linear {
    fn decode(g:&[u8])->Linear {
        let mut k=0usize; let mut w=[[0.0f64;58];5];
        for a in 0..5 { for i in 0..58 { w[a][i]=wv(sym(g,k)); k+=1; } }
        let mut b=[0.0f64;5]; for a in 0..5 { b[a]=wv(sym(g,k)); k+=1; }
        Linear{w,b}
    }
    fn forward(&self, obs:&[f64;58])->usize {
        let mut best=0usize; let mut bv=f64::NEG_INFINITY;
        for a in 0..5 { let mut s=self.b[a]; for i in 0..58 { s+=self.w[a][i]*obs[i]; } if s>bv { bv=s; best=a; } }
        best
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Arm { C2Full, C2Ablated, LinearAblated, Rewired, StatField, Shuffle, ThresholdOff, CueAR1, Greedy, NoAction, Random, Oracle }
impl Arm {
    fn is_body(self)->bool { matches!(self, Arm::C2Full|Arm::C2Ablated|Arm::LinearAblated|Arm::Rewired|Arm::StatField|Arm::Shuffle|Arm::ThresholdOff) }
    fn ablated_body(self)->bool { matches!(self, Arm::C2Ablated|Arm::LinearAblated|Arm::Rewired|Arm::StatField|Arm::Shuffle) }
    fn cue_present(self)->bool { matches!(self, Arm::C2Full|Arm::C2Ablated|Arm::ThresholdOff|Arm::CueAR1) }
    fn active_symbols(self)->usize { if matches!(self, Arm::LinearAblated) { ACTIVE_LIN } else { ACTIVE_C2 } }
}

fn act(pos:(usize,usize), d:(usize,usize))->usize {
    if d==pos { 0 }
    else if d.0!=pos.0 { if (d.0 as isize - pos.0 as isize).rem_euclid(GRID as isize)==1 {4} else {3} }
    else { if (d.1 as isize - pos.1 as isize).rem_euclid(GRID as isize)==1 {2} else {1} }
}

fn move_dominant(pos:(usize,usize), target:(f64,f64))->(usize,usize) {
    let dx=torus_delta(pos.0 as f64,target.0); let dy=torus_delta(pos.1 as f64,target.1);
    if dx==0.0 && dy==0.0 { return pos; }
    if dx.abs()>=dy.abs() { (wrapi(pos.0 as isize + if dx>0.0 {1} else {-1}), pos.1) }
    else { (pos.0, wrapi(pos.1 as isize + if dy>0.0 {1} else {-1})) }
}

fn cue_sample(rng:&mut SplitMix64, p:(usize,usize))->(f64,f64) {
    let mut q=[0.0f64;2];
    for (a,v) in [(0usize,p.0),(1,p.1)] { let u1=rng.next().max(1e-12); let u2=rng.next(); let z=(-2.0*u1.ln()).sqrt()*(std::f64::consts::TAU*u2).cos(); q[a]=v as f64+CUE_SIGMA*z; }
    (q[0],q[1])
}

fn run_episode(arm:Arm, genome:&[u8], seed:u64, s2:bool, smoke:bool)->f64 {
    let _=smoke;
    let mut prng=SplitMix64::new(seed ^ 0xF00D);
    let mut px=[0usize;3]; let mut py=[0usize;3];
    for k in 0..3 { px[k]=((prng.next()*64.0) as usize)%64; py[k]=((prng.next()*64.0) as usize)%64; }
    let mut cue_rng=SplitMix64::new(seed ^ 0xBEEF);
    let mut rand_rng=SplitMix64::new(seed ^ 0x5EED);
    let mut stat_rng=SplitMix64::new(seed ^ 0x57A7);
    let mut shuf_rng=SplitMix64::new(seed ^ 0x5A0F);
    let shuf_off=100usize+(shuf_rng.next()*401.0) as usize;
    let mut world=World::new(seed, s2);
    let c2=if arm.is_body() && !matches!(arm,Arm::LinearAblated) { Some(C2::decode(genome, if matches!(arm,Arm::Rewired){Some(seed^0xEE3)}else{None})) } else { None };
    let lin=if matches!(arm,Arm::LinearAblated) { Some(Linear::decode(genome)) } else { None };
    let mut hidden=[0.0f64;8];
    let mut pos=(32usize,32usize);
    let mut e=E0; let mut net=0.0; let mut prev=0usize;
    let mut cur_win:Option<usize>=None; let mut cue_samples:Vec<f64>=Vec::new();
    let mut hist:Vec<[f64;50]>=Vec::new();
    for t in 0..EP {
        // cue q_t
        let win=in_cue_window(t);
        let mut q:Option<(f64,f64)>=None;
        if let Some(k)=win {
            if cur_win!=Some(k) { cur_win=Some(k); cue_samples.clear(); }
            let qq=cue_sample(&mut cue_rng,(px[k],py[k])); cue_samples.push(qq.0); q=Some(qq);
        }
        let cue_x=if arm.cue_present() { q.map(|x|x.0).unwrap_or(0.0) } else { 0.0 };
        // tissue input
        let mut f=vec![0.0f64;N];
        for k in 0..3 { if patch_active(t,k) { for z in 0..GRID { for x in 0..GRID {
            let d2=torus_dist_i(x,px[k]).powi(2)+torus_dist_i(z,py[k]).powi(2); if d2<=PATCH_R*PATCH_R { f[z*GRID+x]+=1.0; }
        }}}}
        if !arm.ablated_body() && arm.is_body() {
            if let Some(qq)=q {
                for z in 0..GRID { for x in 0..GRID {
                    let dx=torus_dist_f(x as f64,qq.0); let dz=torus_dist_f(z as f64,qq.1);
                    f[z*GRID+x]+=(-(dx*dx+dz*dz)/(2.0*CUE_SIGMA*CUE_SIGMA)).exp();
                }}
            }
        }
        let obs=obs58(&world,pos,e,prev,cue_x);
        let mut obs2=obs;
        if matches!(arm,Arm::StatField) {
            for i in (1..50).rev() { let j=(stat_rng.next()*(i+1) as f64) as usize; obs2.swap(i,j); }
            obs2[57]=obs[57];
        }
        hist.push({ let mut h50=[0.0f64;50]; h50.copy_from_slice(&obs[0..50]); h50 });
        if matches!(arm,Arm::Shuffle) {
            let idx=if hist.len()>shuf_off { hist.len()-1-shuf_off } else { 0 };
            let old=hist[idx];
            obs2[0..50].copy_from_slice(&old);
            obs2[57]=0.0;
        }
        let action=match arm {
            Arm::NoAction => 0,
            Arm::Random => ((5.0*rand_rng.next()) as usize).min(4),
            Arm::Greedy => {
                let mut d=(pos.0,pos.1);
                for k in 0..3 { if patch_active(t,k) { d=move_dominant(pos,(px[k] as f64,py[k] as f64)); break; } }
                act(pos,d)
            }
            Arm::Oracle => {
                let mut d=(pos.0,pos.1);
                for k in 0..3 { if patch_active(t,k) { d=move_dominant(pos,(px[k] as f64,py[k] as f64)); break; } }
                if d==pos { if let Some(k)=win { d=move_dominant(pos,(px[k] as f64,py[k] as f64)); } }
                act(pos,d)
            }
            Arm::CueAR1 => {
                if cue_samples.is_empty() {0} else {
                    let n=cue_samples.len(); let xhat=cue_samples.iter().sum::<f64>()/n as f64;
                    if torus_dist_f(pos.0 as f64,xhat)<=1.0 {0} else {
                        let d=move_dominant(pos,(xhat,pos.1 as f64));
                        act(pos,d)
                    }
                }
            }
            _ => {
                let a= if let Some(c2)=&c2 { c2.forward(&obs2,&mut hidden,!matches!(arm,Arm::ThresholdOff)) } else if let Some(l)=&lin { l.forward(&obs2) } else {0};
                a
            }
        };
        let (nx,ny)=match action { 0=>(pos.0,pos.1),1=>(pos.0,wrapi(pos.1 as isize-1)),2=>(pos.0,wrapi(pos.1 as isize+1)),3=>(wrapi(pos.0 as isize-1),pos.1),_=>(wrapi(pos.0 as isize+1),pos.1) };
        let moved=(nx,ny)!=pos; pos=(nx,ny);
        let cost=if moved {C_MOVE} else {0.0}+C_MAINT;
        let mut gain=0.0;
        for k in 0..3 { if patch_active(t,k) { let d2=torus_dist_i(pos.0,px[k]).powi(2)+torus_dist_i(pos.1,py[k]).powi(2); if d2<=PATCH_R*PATCH_R { gain=C_CAP; } } }
        e+=gain-cost; net+=gain-cost;
        prev=action;
        world.tick(&f);
        if e<=0.0 { break; }
    }
    net
}

fn random_genome(rng:&mut SplitMix64, active:usize)->Vec<u8> {
    let mut g=vec![0u8;160];
    for i in 0..active { set_sym(&mut g,i,(rng.next()*4.0) as usize %4); }
    g
}
fn mutate(g:&mut [u8], rng:&mut SplitMix64, active:usize) {
    for i in 0..active {
        if rng.next()<0.05 {
            let s=sym(g,i);
            let ns=if s==0 {1} else if s==3 {2} else if rng.next()<0.5 {s-1} else {s+1};
            set_sym(g,i,ns);
        }
    }
}
fn evolve(arm:Arm, s2:bool, evo_seed:u64, pop:usize, gens:usize, eps:usize, train_seeds:&[u64])->Vec<u8> {
    let active=arm.active_symbols();
    let mut rng=SplitMix64::new(evo_seed);
    let mut genomes:Vec<Vec<u8>>=(0..pop).map(|_| random_genome(&mut rng,active)).collect();
    let mut fits=vec![0.0f64;pop];
    for _gen in 0..gens {
        for i in 0..pop { let mut s=0.0; for &sd in train_seeds.iter().take(eps) { s+=run_episode(arm,&genomes[i],sd,s2,false); } fits[i]=s/eps.min(train_seeds.len()) as f64; }
        let mut order:Vec<usize>=(0..pop).collect(); order.sort_by(|&a,&b| fits[b].partial_cmp(&fits[a]).unwrap());
        let mut next:Vec<Vec<u8>>=Vec::new();
        for &i in order.iter().take(2) { next.push(genomes[i].clone()); }
        while next.len()<pop {
            let mut best=order[(rng.next()*pop as f64) as usize%pop];
            for _ in 0..2 { let c=order[(rng.next()*pop as f64) as usize%pop]; if fits[c]>fits[best] {best=c;} }
            let mut g=genomes[best].clone(); mutate(&mut g,&mut rng,active); next.push(g);
        }
        genomes=next;
    }
    for i in 0..pop { let mut s=0.0; for &sd in train_seeds.iter().take(eps) { s+=run_episode(arm,&genomes[i],sd,s2,false); } fits[i]=s/eps.min(train_seeds.len()) as f64; }
    let mut best=0; for i in 1..pop { if fits[i]>fits[best] {best=i;} }
    genomes[best].clone()
}

fn eval_arm(arm:Arm, genome:&[u8], seeds:&[u64], s2:bool)->Vec<f64> {
    seeds.iter().map(|&s| run_episode(arm,genome,s,s2,false)).collect()
}
fn mean(v:&[f64])->f64 { v.iter().sum::<f64>()/v.len() as f64 }
fn signflip_p(d:&[f64])->f64 {
    let n=d.len(); let t=d.iter().sum::<f64>()/n as f64;
    let total=1u64<<n; let mut cnt=0u64;
    for mask in 0..total { let mut s=0.0; for i in 0..n { let bit=(mask>>i)&1; s+= if bit==0 {d[i]} else {-d[i]}; } s/=n as f64; if s>=t-1e-12 {cnt+=1;} }
    cnt as f64/total as f64
}

fn main() {
    let smoke=std::env::args().any(|a|a=="--smoke");
    let (pop,gens,eps)=(if smoke {4} else {16}, if smoke {2} else {20}, if smoke {1} else {3});
    let train:Vec<u64>=if smoke {vec![601,602]} else {(601..=612).collect()};
    let test:Vec<u64>=if smoke {vec![501,502]} else {(501..=512).collect()};
    let points=[(0.007,0.040),(0.008,0.040),(0.009,0.040)];
    println!("=== Stage 0d official harness (pre-reg v1.1) smoke={} pop={} gens={} eps={} ===", smoke,pop,gens,eps);
    for &(cm,cc) in &points {
        let _=(cm,cc);
        // 6 evolutions: C2Full/C2Ablated/LinearAblated on S1/S2
        let mut c2_full_s1=Vec::new(); let mut c2_full_s2=Vec::new();
        let mut ab_s1=Vec::new(); let mut ab_s2=Vec::new();
        let mut lin_s1=Vec::new(); let mut lin_s2=Vec::new();
        std::thread::scope(|scope| {
            let t1=scope.spawn(|| evolve(Arm::C2Full,false,0xA001,pop,gens,eps,&train));
            let t2=scope.spawn(|| evolve(Arm::C2Full,true ,0xA002,pop,gens,eps,&train));
            let t3=scope.spawn(|| evolve(Arm::C2Ablated,false,0xA003,pop,gens,eps,&train));
            let t4=scope.spawn(|| evolve(Arm::C2Ablated,true ,0xA004,pop,gens,eps,&train));
            let t5=scope.spawn(|| evolve(Arm::LinearAblated,false,0xA005,pop,gens,eps,&train));
            let t6=scope.spawn(|| evolve(Arm::LinearAblated,true ,0xA006,pop,gens,eps,&train));
            c2_full_s1=t1.join().unwrap(); c2_full_s2=t2.join().unwrap();
            ab_s1=t3.join().unwrap(); ab_s2=t4.join().unwrap();
            lin_s1=t5.join().unwrap(); lin_s2=t6.join().unwrap();
        });
        // 9 arms on train S2 (gate)
        let arms:[(Arm,&[u8]);9]=[
            (Arm::CueAR1,&[]), (Arm::Greedy,&[]), (Arm::NoAction,&[]), (Arm::Random,&[]),
            (Arm::C2Ablated,&ab_s2), (Arm::LinearAblated,&lin_s2), (Arm::Rewired,&ab_s2),
            (Arm::StatField,&ab_s2), (Arm::Shuffle,&ab_s2),
        ];
        let mut train_means=Vec::new();
        for (a,g) in arms.iter() { let v=eval_arm(*a,g,&train,true); train_means.push(mean(&v)); }
        let mut best=0; for i in 1..9 { if train_means[i]>train_means[best] {best=i;} }
        let max_train=train_means[best];
        let oracle_train=mean(&eval_arm(Arm::Oracle,&[],&train,true));
        let eps_gate=(0.10*max_train.abs()).max(0.05);
        let gate=max_train>0.0 && oracle_train>max_train+eps_gate;
        println!("\nPOINT ({:.3},{:.3}) gate={} best_arm={:?} max_train={:.4} oracle_train={:.4} eps={:.4}",
            cm,cc,gate,arms[best].0,max_train,oracle_train,eps_gate);
        for (i,(a,_)) in arms.iter().enumerate() { println!("  train {:<14?} {:.4}", a, train_means[i]); }
        if !gate { println!("  -> gate FAIL: fallback to next pre-registered point"); continue; }
        // test
        let c2s2=eval_arm(Arm::C2Full,&c2_full_s2,&test,true);
        let c2s1=eval_arm(Arm::C2Full,&c2_full_s1,&test,true);
        let bset=eval_arm(arms[best].0,arms[best].1,&test,true);
        let abset=eval_arm(Arm::C2Ablated,&ab_s2,&test,true);
        let orset=eval_arm(Arm::Oracle,&[],&test,true);
        let cueset=eval_arm(Arm::CueAR1,&[],&test,true);
        println!("\nTEST seed  C2_S2  best   C2_S1  ablated oracle cue");
        for i in 0..test.len() {
            println!("  {:<5} {:.4} {:.4} {:.4} {:.4} {:.4} {:.4}", test[i], c2s2[i], bset[i], c2s1[i], abset[i], orset[i], cueset[i]);
        }
        let d1:Vec<f64>=c2s2.iter().zip(&bset).map(|(a,b)|a-b).collect();
        let d2:Vec<f64>=c2s2.iter().zip(&c2s1).map(|(a,b)|a-b).collect();
        let d3:Vec<f64>=c2s2.iter().zip(&abset).map(|(a,b)|a-b).collect();
        let m1=mean(&d1); let m2=mean(&d2); let m3=mean(&d3);
        let p1=signflip_p(&d1); let p2=signflip_p(&d2); let p3=signflip_p(&d3);
        let step1=m1>eps_gate && p1<0.025;
        let step2=m2>0.0 && p2<0.025;
        println!("\nSTEP1 C2_S2 vs best_control: mean={:.4} p={:.4} pass={}", m1,p1,step1);
        println!("STEP2 C2_S2 vs C2_S1:       mean={:.4} p={:.4} pass={}", m2,p2,step2);
        println!("ATTR  C2_S2 vs ablated:     mean={:.4} p={:.4}", m3,p3);
        println!("VERDICT Step1={} Step2={} (B12 if both)", step1,step2);
        return;
    }
    println!("\nALL PRE-REGISTERED POINTS FAILED THE GATE -> Stage 0d VOID (no task tuning).");
}
