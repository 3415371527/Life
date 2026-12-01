//! ③ Stage 0d 正对照诊断 D2：oracle/greedy 监督克隆（预注册 v1.3 §3）。
//!
//! C2 同拓扑（58→8 tanh、8→8 递推、8→5、三偏置、589 实值），BPTT：
//! lr=0.01, epoch=50, trunc=50, restart=3；按 train 净能量选 restart。
//! 主轴=oracle 克隆；greedy 克隆仅报告。
//! 基本门：clone > R + ε₂（R=per-seed max(NoAction,CueAR1)，ε₂=max(0.10|mean R|,0.05)）
//!         且 signflip_p < 0.0125（Holm family {D1,D2-oracle}；D1 p=1.0）。
//! 第二层门：clone test 均值 ≥ 0.8×oracle train 均值 = 2.2421。
//!
//! 跑法：cargo run --release --bin metabolic_info_stage0d_d2

#[derive(Clone, Copy)]
struct SplitMix64(u64);
impl SplitMix64 {
    fn new(seed:u64)->Self { SplitMix64(seed.wrapping_add(0x9E3779B97F4A7C15)) }
    fn next(&mut self)->f64 { self.0=self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z=self.0; z=(z^(z>>30)).wrapping_mul(0xBF58476D1CE4E5B9); z=(z^(z>>27)).wrapping_mul(0x94D049BB133111EB); z^=z>>31; (z>>11) as f64/(1u64<<53) as f64 }
    fn range(&mut self,a:f64,b:f64)->f64 { a+(b-a)*self.next() }
}

const GRID:usize=64; const N:usize=4096; const SQ:f64=64.0; const EP:usize=300;
const E0:f64=1.0; const C_MAINT:f64=0.0005; const C_MOVE:f64=0.007; const C_CAP:f64=0.040;
const PATCH_R:f64=4.0; const CUE_SIGMA:f64=3.0; const CUE_LEAD:usize=20; const PATCH_LIFE:usize=40;
const T_PATCH:[usize;3]=[50,150,250];
const ALIVE_W:isize=6; // 12×12: -6..=5
const D2_THRESHOLD:f64=0.0125; const SECOND_LEVEL:f64=2.2421;

fn wrapi(v:isize)->usize { (((v%GRID as isize)+GRID as isize)%GRID as isize) as usize }
fn torus_delta(from:f64,to:f64)->f64 { let mut d=(to-from).rem_euclid(SQ); if d>SQ/2.0 {d-=SQ;} d }
fn torus_dist_i(a:usize,b:usize)->f64 { let mut d=(a as f64-b as f64).abs().rem_euclid(SQ); if d>SQ/2.0 {d=SQ-d;} d }
fn torus_dist_f(a:f64,b:f64)->f64 { let mut d=(a-b).abs().rem_euclid(SQ); if d>SQ/2.0 {d=SQ-d;} d }
fn patch_active(t:usize,k:usize)->bool { t>=T_PATCH[k] && t<T_PATCH[k]+PATCH_LIFE }
fn in_cue_window(t:usize)->Option<usize> { for k in 0..3 { if t+CUE_LEAD>=T_PATCH[k] && t<T_PATCH[k] { return Some(k); } } None }

#[derive(Clone,Copy)] struct Cell{has_r1:bool,has_r2:bool,alive:bool}
#[derive(Clone)] struct World{ r:Vec<f64>,p1:Vec<f64>,p2:Vec<f64>,cells:Vec<Cell>,decay:Vec<f64>,rng:SplitMix64,s2:bool }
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
        for i in 0..N { if !self.cells[i].alive { continue; } let c=self.cells[i]; if !c.has_r1&&!c.has_r2 { self.cells[i].alive=false; self.r[i]=0.0; self.p1[i]=0.0; self.p2[i]=0.0; continue; } let u=self.r[i].min(2.0); self.r[i]-=u; match (c.has_r1,c.has_r2){(true,true)=>{self.p1[i]+=0.5*u;self.p2[i]+=0.5*u;}(true,false)=>{self.p1[i]+=u;}(false,true)=>{self.p2[i]+=u;}_=>{}} }
        let old1=self.p1.clone(); let old2=self.p2.clone();
        for z in 0..GRID { for x in 0..GRID { let i=z*GRID+x; if !self.cells[i].alive { self.p1[i]=0.0; self.p2[i]=0.0; continue; } let g=GRID as isize; let mut s1=old1[i]; let mut s2v=old2[i]; for (dx,dz) in [(-1isize,0),(1,0),(0,-1),(0,1)] { let nx=(((x as isize+dx)%g+g)%g) as usize; let nz=(((z as isize+dz)%g+g)%g) as usize; let j=nz*GRID+nx; s1+=old1[j]; s2v+=old2[j]; } self.p1[i]=old1[i]*0.95+0.05*(s1/5.0); self.p2[i]=old2[i]*0.95+0.05*(s2v/5.0); } }
        for z in 0..GRID { for x in 0..GRID { let i=z*GRID+x; if !self.cells[i].alive { continue; } let c=self.cells[i]; if !(c.has_r1&&c.has_r2) { continue; } if self.p1[i]>=3.0&&self.p2[i]>=3.0 { let g=GRID as isize; let mut tgt=None; for (dx,dz) in [(-1isize,0),(1,0),(0,-1),(0,1)] { let nx=(((x as isize+dx)%g+g)%g) as usize; let nz=(((z as isize+dz)%g+g)%g) as usize; let j=nz*GRID+nx; if !self.cells[j].alive { tgt=Some(j); break; } } if let Some(j)=tgt { self.p1[i]-=3.0; self.p2[i]-=3.0; self.cells[j]=Cell{has_r1:true,has_r2:true,alive:true}; self.r[j]=0.0; self.p1[j]=0.0; self.p2[j]=0.0; if rng.next()<0.005 { if rng.next()<0.5 { self.cells[j].has_r1=false; } else { self.cells[j].has_r2=false; } } if self.s2 { let u=rng.next(); self.decay[j]=(0.85f64.ln()+u*(0.99f64.ln()-0.85f64.ln())).exp(); } } } } }
        for i in 0..N { if self.cells[i].alive && rng.next()<0.05 { self.cells[i].alive=false; self.r[i]=0.0; self.p1[i]=0.0; self.p2[i]=0.0; } }
        for i in 0..N { self.p1[i]*=self.decay[i]; self.p2[i]*=self.decay[i]; }
        self.rng=rng;
    }
    fn spatial16(&self)->[f64;512] {
        let mut o=[0.0f64;512];
        for bz in 0..16 { for bx in 0..16 { let mut s1=0.0; let mut s2=0.0; for dz in 0..4 { for dx in 0..4 { let i=(bz*4+dz)*GRID+(bx*4+dx); s1+=self.p1[i]; s2+=self.p2[i]; } } let idx=bz*16+bx; o[idx]=s1/16.0; o[256+idx]=s2/16.0; } }
        o
    }
    fn alive12(&self,pos:(usize,usize))->f64 {
        let mut c=0usize;
        for dz in -ALIVE_W..=ALIVE_W-1 { for dx in -ALIVE_W..=ALIVE_W-1 { let x=wrapi(pos.0 as isize+dx); let z=wrapi(pos.1 as isize+dz); if self.cells[z*GRID+x].alive { c+=1; } } }
        c as f64/144.0
    }
}

fn obs58(w:&World,pos:(usize,usize),e:f64,prev:usize,cue_x:f64)->[f64;58] {
    let sp=w.spatial16(); let mut o=[0.0f64;58]; let mut c=0usize;
    for by in 0..4 { for bx in 0..4 { let mut s=0.0; for dy in 0..4 { for dx in 0..4 { s+=sp[(by*4+dy)*16+(bx*4+dx)]; } } o[c]=s/16.0; c+=1; } }
    for by in 0..4 { for bx in 0..4 { let mut s=0.0; for dy in 0..4 { for dx in 0..4 { s+=sp[256+(by*4+dy)*16+(bx*4+dx)]; } } o[c]=s/16.0; c+=1; } }
    let bx=(pos.0/4) as isize; let by=(pos.1/4) as isize; let mut l=32usize;
    for dy in -1isize..=1 { for dx in -1isize..=1 { let nx=(((bx+dx)%16+16)%16) as usize; let nz=(((by+dy)%16+16)%16) as usize; o[l]=sp[nz*16+nx]; l+=1; } }
    for dy in -1isize..=1 { for dx in -1isize..=1 { let nx=(((bx+dx)%16+16)%16) as usize; let nz=(((by+dy)%16+16)%16) as usize; o[l]=sp[256+nz*16+nx]; l+=1; } }
    o[50]=e; o[51]=w.alive12(pos); o[52+prev.min(4)]=1.0; o[57]=cue_x; o
}

fn cue_sample(rng:&mut SplitMix64,p:(usize,usize))->(f64,f64) {
    let mut q=[0.0;2];
    for (a,v) in [(0usize,p.0),(1,p.1)] { let u1=rng.next().max(1e-12); let u2=rng.next(); let z=(-2.0*u1.ln()).sqrt()*(std::f64::consts::TAU*u2).cos(); q[a]=v as f64+CUE_SIGMA*z; }
    (q[0],q[1])
}
fn act(pos:(usize,usize),d:(usize,usize))->usize { if d==pos {0} else if d.0!=pos.0 { if (d.0 as isize-pos.0 as isize).rem_euclid(GRID as isize)==1 {4} else {3} } else { if (d.1 as isize-pos.1 as isize).rem_euclid(GRID as isize)==1 {2} else {1} } }
fn move_dominant(pos:(usize,usize),target:(f64,f64))->(usize,usize) { let dx=torus_delta(pos.0 as f64,target.0); let dy=torus_delta(pos.1 as f64,target.1); if dx==0.0&&dy==0.0 { return pos; } if dx.abs()>=dy.abs() { (wrapi(pos.0 as isize+if dx>0.0 {1} else {-1}),pos.1) } else { (pos.0,wrapi(pos.1 as isize+if dy>0.0 {1} else {-1})) } }
fn oracle_act(pos:(usize,usize),t:usize,win:Option<usize>,px:&[usize;3],py:&[usize;3])->usize { for k in 0..3 { if patch_active(t,k) { return act(pos,move_dominant(pos,(px[k] as f64,py[k] as f64))); } } if let Some(k)=win { return act(pos,move_dominant(pos,(px[k] as f64,py[k] as f64))); } 0 }
fn greedy_act(pos:(usize,usize),t:usize,px:&[usize;3],py:&[usize;3])->usize { for k in 0..3 { if patch_active(t,k) { return act(pos,move_dominant(pos,(px[k] as f64,py[k] as f64))); } } 0 }

// ---- real-valued C2 topology ----
#[derive(Clone)]
struct RNet { w1:[[f64;58];8], w2:[[f64;8];8], w3:[[f64;8];5], b1:[f64;8], b2:[f64;8], b3:[f64;5] }
impl RNet {
    fn new(rng:&mut SplitMix64)->RNet {
        let mut n=RNet{w1:[[0.0;58];8],w2:[[0.0;8];8],w3:[[0.0;8];5],b1:[0.0;8],b2:[0.0;8],b3:[0.0;5]};
        for i in 0..8 { for j in 0..58 { n.w1[i][j]=rng.range(-0.1,0.1); } for j in 0..8 { n.w2[i][j]=rng.range(-0.1,0.1); } for a in 0..5 { n.w3[a][i]=rng.range(-0.1,0.1); } }
        n
    }
    fn fwd(&self,o:&[f64;58],h:&[f64;8])->([f64;5],[f64;8]) {
        let mut nh=[0.0f64;8];
        for i in 0..8 { let mut s=self.b1[i]+self.b2[i]; for j in 0..58 { s+=self.w1[i][j]*o[j]; } for j in 0..8 { s+=self.w2[i][j]*h[j]; } nh[i]=s.tanh(); }
        let mut lg=[0.0f64;5]; for a in 0..5 { let mut s=self.b3[a]; for j in 0..8 { s+=self.w3[a][j]*nh[j]; } lg[a]=s; }
        (lg,nh)
    }
    fn action(&self,o:&[f64;58],h:&mut [f64;8])->usize { let (lg,nh)=self.fwd(o,h); *h=nh; let mut b=0; for a in 1..5 { if lg[a]>lg[b] {b=a;} } b }
}
fn softmax_grad(lg:&[f64;5],label:usize)->[f64;5] {
    let mx=lg.iter().cloned().fold(f64::NEG_INFINITY,f64::max);
    let ex:Vec<f64>=lg.iter().map(|x|(x-mx).exp()).collect(); let s=ex.iter().sum::<f64>();
    let mut d=[0.0;5]; for a in 0..5 { d[a]=ex[a]/s - if label==a {1.0} else {0.0}; } d
}
fn train_seq(net:&mut RNet, obs:&[[f64;58]], labels:&[usize], lr:f64, trunc:usize) {
    let n=obs.len(); let mut h=[0.0f64;8];
    let mut hs=Vec::with_capacity(n); let mut hns=Vec::with_capacity(n); let mut lgs=Vec::with_capacity(n);
    for t in 0..n { let (lg,nh)=net.fwd(&obs[t],&h); hs.push(h); hns.push(nh); lgs.push(lg); h=nh; }
    let mut dw1=[[0.0f64;58];8]; let mut dw2=[[0.0f64;8];8]; let mut dw3=[[0.0f64;8];5];
    let mut db1=[0.0f64;8]; let mut db2=[0.0f64;8]; let mut db3=[0.0f64;5];
    let mut dh=[0.0f64;8];
    for t in (0..n).rev() {
        let dl=softmax_grad(&lgs[t],labels[t]);
        for a in 0..5 { for j in 0..8 { dw3[a][j]+=dl[a]*hns[t][j]; } db3[a]+=dl[a]; }
        let mut dhn=[0.0f64;8]; for j in 0..8 { let mut s=0.0; for a in 0..5 { s+=net.w3[a][j]*dl[a]; } dhn[j]=s; }
        let mut dp=[0.0f64;8]; for j in 0..8 { dp[j]=(dhn[j]+dh[j])*(1.0-hns[t][j]*hns[t][j]); }
        for j in 0..8 { for i in 0..58 { dw1[j][i]+=dp[j]*obs[t][i]; } for k in 0..8 { dw2[j][k]+=dp[j]*hs[t][k]; } db1[j]+=dp[j]; db2[j]+=dp[j]; }
        let mut dhp=[0.0f64;8]; for k in 0..8 { let mut s=0.0; for j in 0..8 { s+=net.w2[j][k]*dp[j]; } dhp[k]=s; }
        dh=dhp;
        if trunc>0 && t%trunc==0 { dh=[0.0;8]; }
    }
    let clip=|g:f64| g.max(-5.0).min(5.0);
    for i in 0..8 { for j in 0..58 { net.w1[i][j]-=lr*clip(dw1[i][j]); } for j in 0..8 { net.w2[i][j]-=lr*clip(dw2[i][j]); } }
    for a in 0..5 { for j in 0..8 { net.w3[a][j]-=lr*clip(dw3[a][j]); } }
    for i in 0..8 { net.b1[i]-=lr*clip(db1[i]); net.b2[i]-=lr*clip(db2[i]); }
    for a in 0..5 { net.b3[a]-=lr*clip(db3[a]); }
}

#[derive(Clone,Copy,PartialEq)] enum Kind { Oracle, Greedy, NoAction, CueAR1, Clone }
fn run_ep(seed:u64, kind:Kind, net:Option<&RNet>, mut collect:Option<&mut Vec<([f64;58],usize)>>, s2:bool)->(f64,Vec<usize>,f64) {
    let mut prng=SplitMix64::new(seed^0xF00D); let mut px=[0usize;3]; let mut py=[0usize;3];
    for k in 0..3 { px[k]=((prng.next()*64.0) as usize)%64; py[k]=((prng.next()*64.0) as usize)%64; }
    let mut cue_rng=SplitMix64::new(seed^0xBEEF); let mut world=World::new(seed,s2);
    let mut pos=(32usize,32usize); let mut e=E0; let mut net_e=0.0; let mut prev=0usize;
    let mut hidden=[0.0f64;8]; let mut cur_win:Option<usize>=None; let mut cue_samples:Vec<f64>=Vec::new();
    let mut acts:Vec<usize>=Vec::new(); let mut cov_sum=0.0; let mut cov_n=0usize;
    for t in 0..EP {
        let win=in_cue_window(t); let mut q:Option<(f64,f64)>=None;
        if let Some(k)=win { if cur_win!=Some(k) { cur_win=Some(k); cue_samples.clear(); } let qq=cue_sample(&mut cue_rng,(px[k],py[k])); cue_samples.push(qq.0); q=Some(qq); }
        let cue_x=q.map(|x|x.0).unwrap_or(0.0);
        let obs=obs58(&world,pos,e,prev,cue_x);
        let action=match kind {
            Kind::Oracle=>oracle_act(pos,t,win,&px,&py),
            Kind::Greedy=>greedy_act(pos,t,&px,&py),
            Kind::NoAction=>0,
            Kind::CueAR1=>{ if cue_samples.is_empty() {0} else { let n=cue_samples.len(); let xh=cue_samples.iter().sum::<f64>()/n as f64; if torus_dist_f(pos.0 as f64,xh)<=1.0 {0} else { let d=move_dominant(pos,(xh,pos.1 as f64)); act(pos,d) } } },
            Kind::Clone=>{ let r=net.unwrap(); r.action(&obs,&mut hidden) }
        };
        if let Some(v)=collect.as_mut() { v.push((obs,action)); }
        acts.push(action);
        let (nx,ny)=match action {0=>(pos.0,pos.1),1=>(pos.0,wrapi(pos.1 as isize-1)),2=>(pos.0,wrapi(pos.1 as isize+1)),3=>(wrapi(pos.0 as isize-1),pos.1),_=>(wrapi(pos.0 as isize+1),pos.1)};
        let moved=(nx,ny)!=pos; pos=(nx,ny); let cost=if moved {C_MOVE} else {0.0}+C_MAINT;
        let mut gain=0.0;
        for k in 0..3 { if patch_active(t,k) { let d2=torus_dist_i(pos.0,px[k]).powi(2)+torus_dist_i(pos.1,py[k]).powi(2); if d2<=PATCH_R*PATCH_R { gain=C_CAP; } } }
        e+=gain-cost; net_e+=gain-cost;
        // coverage: alive fraction around current target
        let target = if let Some(k)=win { Some((px[k],py[k])) } else { let mut a=None; for k in 0..3 { if patch_active(t,k) { a=Some((px[k],py[k])); break; } } a };
        if let Some(tp)=target { cov_sum+=world.alive12(tp); cov_n+=1; }
        prev=action;
        let mut f=vec![0.0f64;N];
        for k in 0..3 { if patch_active(t,k) { for z in 0..GRID { for x in 0..GRID { let d2=torus_dist_i(x,px[k]).powi(2)+torus_dist_i(z,py[k]).powi(2); if d2<=PATCH_R*PATCH_R { f[z*GRID+x]+=1.0; } } } } }
        if let Some(qq)=q { for z in 0..GRID { for x in 0..GRID { let dx=torus_dist_f(x as f64,qq.0); let dz=torus_dist_f(z as f64,qq.1); f[z*GRID+x]+=(-(dx*dx+dz*dz)/(2.0*CUE_SIGMA*CUE_SIGMA)).exp(); } } }
        world.tick(&f);
        if e<=0.0 { break; }
    }
    (net_e,acts,if cov_n>0 {cov_sum/cov_n as f64} else {0.0})
}

fn train_clone(seqs:&[Vec<[f64;58]>], labels:&[Vec<usize>], train_seeds:&[u64], lr:f64, epochs:usize, trunc:usize, restarts:usize, rewire_seed:u64)->RNet {
    let mut best:Option<(f64,RNet)>=None;
    for r in 0..restarts {
        let mut rng=SplitMix64::new(rewire_seed.wrapping_add(r as u64*7919));
        let mut net=RNet::new(&mut rng);
        for _ in 0..epochs { for (s,l) in seqs.iter().zip(labels) { train_seq(&mut net,s,l,lr,trunc); } }
        let mut tot=0.0; for &sd in train_seeds { tot+=run_ep(sd,Kind::Clone,Some(&net),None,true).0; }
        let fit=tot/train_seeds.len() as f64;
        if best.as_ref().map(|(f,_)|fit>*f).unwrap_or(true) { best=Some((fit,net)); }
    }
    best.unwrap().1
}
fn signflip_p(d:&[f64])->f64 { let n=d.len(); let t=d.iter().sum::<f64>()/n as f64; let total=1u64<<n; let mut cnt=0u64; for mask in 0..total { let mut s=0.0; for i in 0..n { let bit=(mask>>i)&1; s+=if bit==0 {d[i]} else {-d[i]}; } s/=n as f64; if s>=t-1e-12 {cnt+=1;} } cnt as f64/total as f64 }
fn mean(v:&[f64])->f64 { v.iter().sum::<f64>()/v.len() as f64 }

fn main() {
    let train:Vec<u64>=(601..=612).collect(); let test:Vec<u64>=(501..=512).collect();
    println!("=== D2 oracle/greedy clone (pre-reg v1.3 §3) ===");
    // collect oracle/greedy sequences
    let mut or_seqs:Vec<Vec<[f64;58]>>=Vec::new(); let mut or_labs:Vec<Vec<usize>>=Vec::new();
    let mut gr_seqs:Vec<Vec<[f64;58]>>=Vec::new(); let mut gr_labs:Vec<Vec<usize>>=Vec::new();
    let mut oracle_train=Vec::new(); let mut cov_sum=0.0; let mut cov_n=0usize;
    for &s in &train {
        let mut seq=Vec::new(); let (n,_,cov)=run_ep(s,Kind::Oracle,None,Some(&mut seq),true); oracle_train.push(n); cov_sum+=cov; cov_n+=1;
        let labs:Vec<usize>=seq.iter().map(|(_,a)|*a).collect(); or_seqs.push(seq.into_iter().map(|(o,_)|o).collect()); or_labs.push(labs);
    }
    for &s in &train {
        let mut seq=Vec::new(); let _=run_ep(s,Kind::Greedy,None,Some(&mut seq),true);
        let labs:Vec<usize>=seq.iter().map(|(_,a)|*a).collect(); gr_seqs.push(seq.into_iter().map(|(o,_)|o).collect()); gr_labs.push(labs);
    }
    let oracle_train_mean=mean(&oracle_train); let coverage=cov_sum/cov_n as f64;
    println!("oracle train mean={:.4}; tissue visibility coverage={:.4}",oracle_train_mean,coverage);
    // train oracle clone (primary) and greedy clone (report)
    let or_net=train_clone(&or_seqs,&or_labs,&train,0.01,50,50,3,0xD2A);
    let gr_net=train_clone(&gr_seqs,&gr_labs,&train,0.01,50,50,3,0xD2B);
    // test
    let mut clone=Vec::new(); let mut rvec=Vec::new(); let mut or_actions_match=0usize; let mut or_actions_n=0usize;
    for &s in &test {
        let (cn,cacts,_)=run_ep(s,Kind::Clone,Some(&or_net),None,true);
        let (na,_,_)=run_ep(s,Kind::NoAction,None,None,true);
        let (cu,_,_)=run_ep(s,Kind::CueAR1,None,None,true);
        let r=na.max(cu);
        // accuracy vs oracle action at the clone's trajectory: recompute oracle label at same ticks? approximate: compare actions to oracle rollout actions (different trajectory) is not fair; report train accuracy separately below
        clone.push(cn); rvec.push(r);
        let _=(cacts, &mut or_actions_match, &mut or_actions_n);
    }
    let d:Vec<f64>=clone.iter().zip(&rvec).map(|(a,b)|a-b).collect();
    let m=mean(&d); let p=signflip_p(&d); let eps2=(0.10*mean(&rvec).abs()).max(0.05);
    let basic = m>eps2 && p<D2_THRESHOLD;
    let second = mean(&clone)>=SECOND_LEVEL;
    println!("\nD2 oracle clone vs R=max(NoAction,CueAR1): mean={:.4} eps2={:.4} signflip_p={:.4}",m,eps2,p);
    println!("basic_gate(mean>eps2 & p<0.0125)={} ; second_level(mean>={})={}",basic,SECOND_LEVEL,second);
    println!("clone test mean={:.4}; greedy clone test mean={:.4}",mean(&clone),mean(&(0..test.len()).map(|i|run_ep(test[i],Kind::Clone,Some(&gr_net),None,true).0).collect::<Vec<_>>()));
    // train accuracy of the oracle clone on the collected obs
    let mut acc=0usize; let mut tot=0usize;
    for (seq,labs) in or_seqs.iter().zip(&or_labs) { let mut h=[0.0f64;8]; for (o,l) in seq.iter().zip(labs) { let a=or_net.action(o,&mut h); if a==*l {acc+=1;} tot+=1; } }
    println!("oracle clone train accuracy={:.4}",acc as f64/tot as f64);
    println!("D1 p=1.0; Holm family {{D1,D2-oracle}}; D2 p<0.0125 => D2 significant; D1 p<0.025 fails.");
    println!("coverage={:.4} (clone ceiling <100% due to tissue visibility)",coverage);
    println!("labels: C1=FAIL; oracle clone basic={} second={} ; B4/B5 未决 unless second gate passes",basic,second);
}
