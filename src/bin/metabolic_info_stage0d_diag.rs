//! ③ Stage 0d 正对照诊断 D1：C1 全局读出（预注册 v1.3 §2）。
//!
//! - 特征：512 维 P 场（16×16×2，full body），tick 前组织态；
//! - 目标：oracle 动作 one-hot；ridge λ=1，train 601–612 的 oracle rollout；
//! - test 501–512：C1 rollout 净能量 vs Greedy；paired d_i=C1_i−Greedy_i；
//!   通过 = mean(d)>0.0847 且官方 signflip_p（幅值加权 2¹² one-sided）过门。
//!
//! 跑法：cargo run --release --bin metabolic_info_stage0d_diag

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
const T_PATCH: [usize; 3] = [50,150,250];
const EPS_GATE: f64 = 0.0847;

fn wrapi(v:isize)->usize { (((v%GRID as isize)+GRID as isize)%GRID as isize) as usize }
fn torus_delta(from:f64,to:f64)->f64 { let mut d=(to-from).rem_euclid(SQ); if d>SQ/2.0 {d-=SQ;} d }
fn torus_dist_f(a:f64,b:f64)->f64 { let mut d=(a-b).abs().rem_euclid(SQ); if d>SQ/2.0 {d=SQ-d;} d }
fn torus_dist_i(a:usize,b:usize)->f64 { let mut d=(a as f64-b as f64).abs().rem_euclid(SQ); if d>SQ/2.0 {d=SQ-d;} d }
fn patch_active(t:usize,k:usize)->bool { t>=T_PATCH[k] && t<T_PATCH[k]+PATCH_LIFE }
fn in_cue_window(t:usize)->Option<usize> { for k in 0..3 { if t+CUE_LEAD>=T_PATCH[k] && t<T_PATCH[k] { return Some(k); } } None }

#[derive(Clone, Copy)]
struct Cell { has_r1: bool, has_r2: bool, alive: bool }
#[derive(Clone)]
struct World { r:Vec<f64>, p1:Vec<f64>, p2:Vec<f64>, cells:Vec<Cell>, decay:Vec<f64>, rng:SplitMix64, s2:bool }
impl World {
    fn new(seed:u64,s2:bool)->World {
        let mut rng=SplitMix64::new(seed);
        let mut decay=vec![0.95f64;N];
        if s2 { for i in 0..N { let u=rng.next(); decay[i]=(0.85f64.ln()+u*(0.99f64.ln()-0.85f64.ln())).exp(); } }
        let mut cells=vec![Cell{has_r1:true,has_r2:true,alive:false};N];
        let mut p1=vec![0.0;N]; let mut p2=vec![0.0;N];
        for z in 0..GRID { for x in 0..GRID { if (x+z)%2==0 { let i=z*GRID+x; cells[i].alive=true; p1[i]=3.0; p2[i]=3.0; } } }
        World{r:vec![0.0;N],p1,p2,cells,decay,rng,s2}
    }
    fn tick(&mut self,f:&[f64]) {
        let mut rng=self.rng;
        for i in 0..N { if self.cells[i].alive { self.r[i]+=0.5*f[i]; } }
        for i in 0..N {
            if !self.cells[i].alive { continue; }
            let c=self.cells[i];
            if !c.has_r1 && !c.has_r2 { self.cells[i].alive=false; self.r[i]=0.0; self.p1[i]=0.0; self.p2[i]=0.0; continue; }
            let u=self.r[i].min(2.0); self.r[i]-=u;
            match (c.has_r1,c.has_r2) { (true,true)=>{self.p1[i]+=0.5*u;self.p2[i]+=0.5*u;} (true,false)=>{self.p1[i]+=u;} (false,true)=>{self.p2[i]+=u;} _=>{} }
        }
        let old1=self.p1.clone(); let old2=self.p2.clone();
        for z in 0..GRID { for x in 0..GRID {
            let i=z*GRID+x;
            if !self.cells[i].alive { self.p1[i]=0.0; self.p2[i]=0.0; continue; }
            let g=GRID as isize; let mut s1=old1[i]; let mut s2v=old2[i];
            for (dx,dz) in [(-1isize,0),(1,0),(0,-1),(0,1)] { let nx=(((x as isize+dx)%g+g)%g) as usize; let nz=(((z as isize+dz)%g+g)%g) as usize; let j=nz*GRID+nx; s1+=old1[j]; s2v+=old2[j]; }
            self.p1[i]=old1[i]*0.95+0.05*(s1/5.0); self.p2[i]=old2[i]*0.95+0.05*(s2v/5.0);
        }}
        for z in 0..GRID { for x in 0..GRID {
            let i=z*GRID+x;
            if !self.cells[i].alive { continue; }
            let c=self.cells[i];
            if !(c.has_r1 && c.has_r2) { continue; }
            if self.p1[i]>=3.0 && self.p2[i]>=3.0 {
                let g=GRID as isize; let mut tgt=None;
                for (dx,dz) in [(-1isize,0),(1,0),(0,-1),(0,1)] { let nx=(((x as isize+dx)%g+g)%g) as usize; let nz=(((z as isize+dz)%g+g)%g) as usize; let j=nz*GRID+nx; if !self.cells[j].alive { tgt=Some(j); break; } }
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
    fn spatial16(&self)->[f64;512] {
        let mut o=[0.0f64;512];
        for bz in 0..16 { for bx in 0..16 {
            let mut s1=0.0; let mut s2=0.0;
            for dz in 0..4 { for dx in 0..4 { let i=(bz*4+dz)*GRID+(bx*4+dx); s1+=self.p1[i]; s2+=self.p2[i]; } }
            let idx=bz*16+bx; o[idx]=s1/16.0; o[256+idx]=s2/16.0;
        }}
        o
    }
}

fn cue_sample(rng:&mut SplitMix64,p:(usize,usize))->(f64,f64) {
    let mut q=[0.0f64;2];
    for (a,v) in [(0usize,p.0),(1,p.1)] { let u1=rng.next().max(1e-12); let u2=rng.next(); let z=(-2.0*u1.ln()).sqrt()*(std::f64::consts::TAU*u2).cos(); q[a]=v as f64+CUE_SIGMA*z; }
    (q[0],q[1])
}
fn act(pos:(usize,usize),d:(usize,usize))->usize {
    if d==pos {0} else if d.0!=pos.0 { if (d.0 as isize-pos.0 as isize).rem_euclid(GRID as isize)==1 {4} else {3} } else { if (d.1 as isize-pos.1 as isize).rem_euclid(GRID as isize)==1 {2} else {1} }
}
fn move_dominant(pos:(usize,usize),target:(f64,f64))->(usize,usize) {
    let dx=torus_delta(pos.0 as f64,target.0); let dy=torus_delta(pos.1 as f64,target.1);
    if dx==0.0 && dy==0.0 { return pos; }
    if dx.abs()>=dy.abs() { (wrapi(pos.0 as isize+if dx>0.0 {1} else {-1}),pos.1) } else { (pos.0,wrapi(pos.1 as isize+if dy>0.0 {1} else {-1})) }
}
fn oracle_act(pos:(usize,usize),t:usize,win:Option<usize>,px:&[usize;3],py:&[usize;3])->usize {
    for k in 0..3 { if patch_active(t,k) { return act(pos,move_dominant(pos,(px[k] as f64,py[k] as f64))); } }
    if let Some(k)=win { return act(pos,move_dominant(pos,(px[k] as f64,py[k] as f64))); }
    0
}
fn greedy_act(pos:(usize,usize),t:usize,px:&[usize;3],py:&[usize;3])->usize {
    for k in 0..3 { if patch_active(t,k) { return act(pos,move_dominant(pos,(px[k] as f64,py[k] as f64))); } }
    0
}

fn run_rollout(seed:u64, s2:bool, mode:u8, c1:Option<&C1>, mut collect:Option<&mut Vec<([f64;512],usize)>>)->f64 {
    let mut prng=SplitMix64::new(seed^0xF00D);
    let mut px=[0usize;3]; let mut py=[0usize;3];
    for k in 0..3 { px[k]=((prng.next()*64.0) as usize)%64; py[k]=((prng.next()*64.0) as usize)%64; }
    let mut cue_rng=SplitMix64::new(seed^0xBEEF);
    let mut world=World::new(seed,s2);
    let mut pos=(32usize,32usize); let mut e=E0; let mut net=0.0;
    for t in 0..EP {
        let win=in_cue_window(t);
        let mut q:Option<(f64,f64)>=None;
        if let Some(k)=win { q=Some(cue_sample(&mut cue_rng,(px[k],py[k]))); }
        let feat=world.spatial16();
        let action=match mode {
            0=>oracle_act(pos,t,win,&px,&py),
            1=>greedy_act(pos,t,&px,&py),
            _=>{ let c=c1.unwrap(); let mut best=0usize; let mut bv=f64::NEG_INFINITY; for a in 0..5 { let mut s=c.bias[a]; for i in 0..512 { s+=c.w[i][a]*((feat[i]-c.mean[i])/c.std[i]); } if s>bv {bv=s;best=a;} } best }
        };
        if let Some(v)=collect.as_mut() { v.push((feat,action)); }
        let (nx,ny)=match action {0=>(pos.0,pos.1),1=>(pos.0,wrapi(pos.1 as isize-1)),2=>(pos.0,wrapi(pos.1 as isize+1)),3=>(wrapi(pos.0 as isize-1),pos.1),_=>(wrapi(pos.0 as isize+1),pos.1)};
        let moved=(nx,ny)!=pos; pos=(nx,ny);
        let cost=if moved {C_MOVE} else {0.0}+C_MAINT;
        let mut gain=0.0;
        for k in 0..3 { if patch_active(t,k) { let d2=torus_dist_i(pos.0,px[k]).powi(2)+torus_dist_i(pos.1,py[k]).powi(2); if d2<=PATCH_R*PATCH_R { gain=C_CAP; } } }
        e+=gain-cost; net+=gain-cost;
        let mut f=vec![0.0f64;N];
        for k in 0..3 { if patch_active(t,k) { for z in 0..GRID { for x in 0..GRID { let d2=torus_dist_i(x,px[k]).powi(2)+torus_dist_i(z,py[k]).powi(2); if d2<=PATCH_R*PATCH_R { f[z*GRID+x]+=1.0; } } } } }
        if let Some(qq)=q { for z in 0..GRID { for x in 0..GRID { let dx=torus_dist_f(x as f64,qq.0); let dz=torus_dist_f(z as f64,qq.1); f[z*GRID+x]+=(-(dx*dx+dz*dz)/(2.0*CUE_SIGMA*CUE_SIGMA)).exp(); } } }
        world.tick(&f);
        if e<=0.0 { break; }
    }
    net
}

struct C1 { mean:[f64;512], std:[f64;512], w:Vec<[f64;5]>, bias:[f64;5] }
fn fit_c1(rows:&[([f64;512],usize)])->C1 {
    let n=rows.len();
    let mut mean=[0.0f64;512]; let mut std=[0.0f64;512];
    for (x,_) in rows { for i in 0..512 { mean[i]+=x[i]; } }
    for i in 0..512 { mean[i]/=n as f64; }
    for (x,_) in rows { for i in 0..512 { let d=x[i]-mean[i]; std[i]+=d*d; } }
    for i in 0..512 { std[i]=(std[i]/n as f64).sqrt().max(1e-9); }
    let d=512usize;
    let mut gram=vec![vec![0.0f64;d];d];
    for (x,_) in rows { for a in 0..d { let va=(x[a]-mean[a])/std[a]; if va==0.0 {continue;} for b in a..d { gram[a][b]+=va*((x[b]-mean[b])/std[b]); } } }
    for a in 0..d { for b in 0..a { gram[a][b]=gram[b][a]; } }
    let mut bias=[0.0f64;5];
    for a in 0..5 { bias[a]=rows.iter().filter(|(_,y)|*y==a).count() as f64/n as f64; }
    let mut w=Vec::with_capacity(512);
    for _ in 0..512 { w.push([0.0f64;5]); }
    for cls in 0..5 {
        let mut b=vec![0.0f64;d];
        for (x,y) in rows { if *y==cls { for a in 0..d { b[a]+=((x[a]-mean[a])/std[a]) * (1.0-bias[cls]); } } }
        let sol=solve_ridge(&gram,&b,1.0);
        for i in 0..d { w[i][cls]=sol[i]; }
    }
    C1{mean,std,w,bias}
}
fn solve_ridge(g:&[Vec<f64>],b:&[f64],lambda:f64)->Vec<f64> {
    let k=b.len(); let mut aug:Vec<Vec<f64>>=(0..k).map(|a| { let mut r=g[a].clone(); r[a]+=lambda; r.push(b[a]); r }).collect();
    for c in 0..k { let mut piv=c; for r in (c+1)..k { if aug[r][c].abs()>aug[piv][c].abs() { piv=r; } } aug.swap(c,piv); if aug[c][c].abs()<1e-12 {continue;} for r in (c+1)..k { let f=aug[r][c]/aug[c][c]; for cc in c..=k { aug[r][cc]-=f*aug[c][cc]; } } }
    let mut w=vec![0.0f64;k];
    for c in (0..k).rev() { if aug[c][c].abs()<1e-12 {continue;} let mut s=aug[c][k]; for cc in (c+1)..k { s-=aug[c][cc]*w[cc]; } w[c]=s/aug[c][c]; }
    w
}
fn signflip_p(d:&[f64])->f64 {
    let n=d.len(); let t=d.iter().sum::<f64>()/n as f64; let total=1u64<<n; let mut cnt=0u64;
    for mask in 0..total { let mut s=0.0; for i in 0..n { let bit=(mask>>i)&1; s+=if bit==0 {d[i]} else {-d[i]}; } s/=n as f64; if s>=t-1e-12 {cnt+=1;} }
    cnt as f64/total as f64
}
fn mean(v:&[f64])->f64 { v.iter().sum::<f64>()/v.len() as f64 }

fn main() {
    let train:Vec<u64>=(601..=612).collect();
    let test:Vec<u64>=(501..=512).collect();
    println!("=== D1 C1 global readout (pre-reg v1.3) ===");
    let mut rows:Vec<([f64;512],usize)>=Vec::new();
    for &s in &train { let _=run_rollout(s,true,0,None,Some(&mut rows)); }
    println!("train rows={}",rows.len());
    let c1=fit_c1(&rows);
    let mut dc1=Vec::new(); let mut dgr=Vec::new();
    for &s in &test {
        let c=run_rollout(s,true,2,Some(&c1),None);
        let g=run_rollout(s,true,1,None,None);
        println!("TEST seed {} C1={:.4} Greedy={:.4}",s,c,g);
        dc1.push(c); dgr.push(g);
    }
    let d:Vec<f64>=dc1.iter().zip(&dgr).map(|(a,b)|a-b).collect();
    let m=mean(&d); let p=signflip_p(&d);
    println!("\nD1 C1 vs Greedy: mean={:.4} (eps={}) signflip_p={:.4} mean>eps={} p<0.025={}",m,EPS_GATE,p,m>EPS_GATE,p<0.025);
    println!("NOTE: Holm family={{D1,D2-oracle}} pending D2; thresholds 0.0125/0.025 on signflip_p.");
}
