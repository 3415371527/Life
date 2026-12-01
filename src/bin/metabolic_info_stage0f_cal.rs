//! ③ Stage 0f K0 定标（预注册 v1.0）：warm-up 稳态 + 测量窗三阈值（阈值不动）。
//!
//! 每个 baseline ∈ {0.5,1,1.5,2,3}：
//!   W 网格 {0,50,100,150,200,300}；tissue-only [0,W)；W 处 spawn forager [W,W+300)。
//!   K0a：alive(X)=mean[X−50,X)；train 601–612 全 12 seed 满足 |a(W+50)−a(W)|/a(W)<5% 且 |a(W+100)−a(W+50)|/a(W+50)<5%；W 升序第一，冻结。
//!   K0b：[W,W+300) 测量窗覆盖≥0.20、对比度≥2.0、漂移<0.15；baseline 升序第一；test 501–512 泛化。
//!
//! 跑法：cargo run --release --bin metabolic_info_stage0f_cal

#[derive(Clone,Copy)]
struct SplitMix64(u64);
impl SplitMix64 { fn new(seed:u64)->Self{SplitMix64(seed.wrapping_add(0x9E3779B97F4A7C15))} fn next(&mut self)->f64{self.0=self.0.wrapping_add(0x9E3779B97F4A7C15);let mut z=self.0;z=(z^(z>>30)).wrapping_mul(0xBF58476D1CE4E5B9);z=(z^(z>>27)).wrapping_mul(0x94D049BB133111EB);z^=z>>31;(z>>11) as f64/(1u64<<53) as f64} }

const GRID:usize=64; const N:usize=4096; const SQ:f64=64.0; const M:usize=300;
const E0:f64=1.0; const C_MAINT:f64=0.0005; const C_MOVE:f64=0.007; const C_CAP:f64=0.040;
const PATCH_R:f64=4.0; const CUE_SIGMA:f64=3.0; const CUE_LEAD:usize=20; const PATCH_LIFE:usize=40;
const WIN_W:isize=6;

fn wrapi(v:isize)->usize { (((v%GRID as isize)+GRID as isize)%GRID as isize) as usize }
fn torus_dist_i(a:usize,b:usize)->f64 { let mut d=(a as f64-b as f64).abs().rem_euclid(SQ); if d>SQ/2.0 {d=SQ-d;} d }
fn torus_delta(from:f64,to:f64)->f64 { let mut d=(to-from).rem_euclid(SQ); if d>SQ/2.0 {d-=SQ;} d }
fn patch_active(t:usize,k:usize)->bool { t>=50+100*k && t<50+100*k+PATCH_LIFE }
fn cue_window(t:usize,k:usize)->bool { t+CUE_LEAD>=50+100*k && t<50+100*k }

#[derive(Clone,Copy)] struct Cell{has_r1:bool,has_r2:bool,alive:bool}
#[derive(Clone)] struct World{ r:Vec<f64>,p1:Vec<f64>,p2:Vec<f64>,cells:Vec<Cell>,decay:Vec<f64>,rng:SplitMix64,s2:bool }
impl World {
    fn new(seed:u64)->World { let mut rng=SplitMix64::new(seed); let mut decay=vec![0.95f64;N]; for i in 0..N { let u=rng.next(); decay[i]=(0.85f64.ln()+u*(0.99f64.ln()-0.85f64.ln())).exp(); } let mut cells=vec![Cell{has_r1:true,has_r2:true,alive:false};N]; let mut p1=vec![0.0;N]; let mut p2=vec![0.0;N]; for z in 0..GRID{for x in 0..GRID{if (x+z)%2==0{let i=z*GRID+x;cells[i].alive=true;p1[i]=3.0;p2[i]=3.0;}}} World{r:vec![0.0;N],p1,p2,cells,decay,rng,s2:true} }
    fn tick(&mut self,f:&[f64]) { let mut rng=self.rng; for i in 0..N { if self.cells[i].alive { self.r[i]+=0.5*f[i]; } } for i in 0..N { if !self.cells[i].alive {continue;} let c=self.cells[i]; if !c.has_r1&&!c.has_r2 {self.cells[i].alive=false;self.r[i]=0.0;self.p1[i]=0.0;self.p2[i]=0.0;continue;} let u=self.r[i].min(2.0); self.r[i]-=u; match(c.has_r1,c.has_r2){(true,true)=>{self.p1[i]+=0.5*u;self.p2[i]+=0.5*u;}(true,false)=>{self.p1[i]+=u;}(false,true)=>{self.p2[i]+=u;}_=>{}} } let o1=self.p1.clone();let o2=self.p2.clone(); for z in 0..GRID{for x in 0..GRID{let i=z*GRID+x; if !self.cells[i].alive{self.p1[i]=0.0;self.p2[i]=0.0;continue;} let g=GRID as isize;let mut s1=o1[i];let mut s2v=o2[i];for(dx,dz)in[(-1isize,0),(1,0),(0,-1),(0,1)]{let nx=(((x as isize+dx)%g+g)%g) as usize;let nz=(((z as isize+dz)%g+g)%g) as usize;let j=nz*GRID+nx;s1+=o1[j];s2v+=o2[j];} self.p1[i]=o1[i]*0.95+0.05*(s1/5.0);self.p2[i]=o2[i]*0.95+0.05*(s2v/5.0);}} for z in 0..GRID{for x in 0..GRID{let i=z*GRID+x;if !self.cells[i].alive{continue;}let c=self.cells[i];if !(c.has_r1&&c.has_r2){continue;}if self.p1[i]>=3.0&&self.p2[i]>=3.0{let g=GRID as isize;let mut tgt=None;for(dx,dz)in[(-1isize,0),(1,0),(0,-1),(0,1)]{let nx=(((x as isize+dx)%g+g)%g) as usize;let nz=(((z as isize+dz)%g+g)%g) as usize;let j=nz*GRID+nx;if !self.cells[j].alive{tgt=Some(j);break;}}if let Some(j)=tgt{self.p1[i]-=3.0;self.p2[i]-=3.0;self.cells[j]=Cell{has_r1:true,has_r2:true,alive:true};self.r[j]=0.0;self.p1[j]=0.0;self.p2[j]=0.0;if rng.next()<0.005{if rng.next()<0.5{self.cells[j].has_r1=false;}else{self.cells[j].has_r2=false;}}let u=rng.next();self.decay[j]=(0.85f64.ln()+u*(0.99f64.ln()-0.85f64.ln())).exp();}}}} for i in 0..N{if self.cells[i].alive&&rng.next()<0.05{self.cells[i].alive=false;self.r[i]=0.0;self.p1[i]=0.0;self.p2[i]=0.0;}} for i in 0..N{self.p1[i]*=self.decay[i];self.p2[i]*=self.decay[i];} self.rng=rng; }
    fn alive(&self)->usize{self.cells.iter().filter(|c|c.alive).count()}
}

fn cue_sample(rng:&mut SplitMix64,p:(usize,usize))->(f64,f64){let mut q=[0.0;2];for(a,v)in[(0usize,p.0),(1,p.1)]{let u1=rng.next().max(1e-12);let u2=rng.next();let z=(-2.0*u1.ln()).sqrt()*(std::f64::consts::TAU*u2).cos();q[a]=v as f64+CUE_SIGMA*z;}(q[0],q[1])}
fn act(pos:(usize,usize),d:(usize,usize))->usize{if d==pos{0}else if d.0!=pos.0{if(d.0 as isize-pos.0 as isize).rem_euclid(GRID as isize)==1{4}else{3}}else{if(d.1 as isize-pos.1 as isize).rem_euclid(GRID as isize)==1{2}else{1}}}
fn move_dominant(pos:(usize,usize),target:(f64,f64))->(usize,usize){let dx=torus_delta(pos.0 as f64,target.0);let dy=torus_delta(pos.1 as f64,target.1);if dx==0.0&&dy==0.0{return pos;}if dx.abs()>=dy.abs(){(wrapi(pos.0 as isize+if dx>0.0{1}else{-1}),pos.1)}else{(pos.0,wrapi(pos.1 as isize+if dy>0.0{1}else{-1}))}}
fn oracle_act(pos:(usize,usize),t:usize,kmax:usize,px:&[usize],py:&[usize])->usize{for k in 0..kmax{if patch_active(t,k){return act(pos,move_dominant(pos,(px[k] as f64,py[k] as f64)));}}for k in 0..kmax{if cue_window(t,k){return act(pos,move_dominant(pos,(px[k] as f64,py[k] as f64)));}}0}
fn win_stats(w:&World,c:(usize,usize))->(f64,f64){let mut a=0usize;let mut p=0.0;for dz in -WIN_W..=WIN_W-1{for dx in -WIN_W..=WIN_W-1{let x=wrapi(c.0 as isize+dx);let z=wrapi(c.1 as isize+dz);let i=z*GRID+x;if w.cells[i].alive{a+=1;}p+=w.p1[i]+w.p2[i];}}(a as f64/144.0,p/144.0)}

struct RunOut { a_w:f64,a_w50:f64,a_w100:f64, cov:f64,con:f64,con_n:usize,tgt_n:usize, drift:f64 }

fn run_0f(seed:u64,baseline:f64,warm:usize)->RunOut{
    let total=warm+M;
    let kmax=((total.saturating_sub(50))/100)+1;
    let mut prng=SplitMix64::new(seed^0xF00D);
    let mut px=vec![0usize;kmax]; let mut py=vec![0usize;kmax];
    for k in 0..kmax { px[k]=((prng.next()*64.0) as usize)%64; py[k]=((prng.next()*64.0) as usize)%64; }
    let mut cue_rng=SplitMix64::new(seed^0xBEEF);
    let mut world=World::new(seed);
    let mut pos=(32usize,32usize); let mut e=E0;
    // alive samples for K0a windows
    let mut alive_hist:Vec<f64>=Vec::with_capacity(total);
    let mut cov=0.0; let mut con=0.0; let mut con_n=0usize; let mut tgt_n=0usize;
    let mut mf=0.0; let mut ms=0.0; let mut nf=0usize; let mut ns=0usize;
    for t in 0..total {
        let mut q:Option<(f64,f64)>=None;
        for k in 0..kmax { if cue_window(t,k) { q=Some(cue_sample(&mut cue_rng,(px[k],py[k]))); break; } }
        if t>=warm {
            let action=oracle_act(pos,t,kmax,&px,&py);
            let (nx,ny)=match action{0=>(pos.0,pos.1),1=>(pos.0,wrapi(pos.1 as isize-1)),2=>(pos.0,wrapi(pos.1 as isize+1)),3=>(wrapi(pos.0 as isize-1),pos.1),_=>(wrapi(pos.0 as isize+1),pos.1)};
            let moved=(nx,ny)!=pos; pos=(nx,ny); let cost=if moved{C_MOVE}else{0.0}+C_MAINT;
            let mut gain=0.0;
            for k in 0..kmax { if patch_active(t,k){let d2=torus_dist_i(pos.0,px[k]).powi(2)+torus_dist_i(pos.1,py[k]).powi(2);if d2<=PATCH_R*PATCH_R{gain=C_CAP;}} }
            e+=gain-cost;
            // target for K0b (before the tissue tick)
            let mut tgt:Option<(usize,usize)>=None;
            for k in 0..kmax { if patch_active(t,k){tgt=Some((px[k],py[k]));break;} }
            if tgt.is_none(){for k in 0..kmax { if cue_window(t,k){tgt=Some((px[k],py[k]));break;} }}
            if let Some(tp)=tgt { let (a,p)=win_stats(&world,tp); cov+=a; tgt_n+=1; let antip=((tp.0+32)%64,(tp.1+32)%64); let (_,pa)=win_stats(&world,antip); if pa>1e-9 {con+=p/pa; con_n+=1;} }
        }
        // tissue input = baseline + patch + cue
        let mut f=vec![baseline;N];
        for k in 0..kmax { if patch_active(t,k){for z in 0..GRID{for x in 0..GRID{let d2=torus_dist_i(x,px[k]).powi(2)+torus_dist_i(z,py[k]).powi(2);if d2<=PATCH_R*PATCH_R{f[z*GRID+x]+=1.0;}}}}}
        if let Some(qq)=q { for z in 0..GRID{for x in 0..GRID{let dx=(x as f64-qq.0).abs().rem_euclid(SQ);let dx=if dx>SQ/2.0{SQ-dx}else{dx};let dz=(z as f64-qq.1).abs().rem_euclid(SQ);let dz=if dz>SQ/2.0{SQ-dz}else{dz};f[z*GRID+x]+=(-(dx*dx+dz*dz)/(2.0*CUE_SIGMA*CUE_SIGMA)).exp();}}}
        world.tick(&f);
        let al=world.alive() as f64; alive_hist.push(al);
        if t>=warm { let half=warm+M/2; if t<half {mf+=al;nf+=1;} else {ms+=al;ns+=1;} }
        if t>=warm && e<=0.0 { // forager dead; continue tissue? for measurement, stop counting targets? keep tissue ticking
        }
    }
    let aliv=|x:usize|->f64{ if x<50 { f64::NAN } else { alive_hist[x-50..x].iter().sum::<f64>()/50.0 } };
    let a_w=aliv(warm); let a_w50=aliv(warm+50); let a_w100=aliv(warm+100);
    let drift=(ms/nf.max(1) as f64 - mf/nf.max(1) as f64).abs()/ (mf/nf.max(1) as f64).max(1e-9);
    // note: the drift's halves: use nf/ns properly
    let md=mf/nf.max(1) as f64; let sd=ms/ns.max(1) as f64; let drift=(sd-md).abs()/md.max(1e-9);
    RunOut{a_w,a_w50,a_w100,cov,con,con_n,tgt_n,drift}
}

fn k0a_all(seeds:&[u64],b:f64,w:usize)->bool{
    if w<50 { return false; }
    for &s in seeds { let r=run_0f(s,b,w); if !(r.a_w.is_finite() && r.a_w50.is_finite() && r.a_w100.is_finite()) { return false; } if !( (r.a_w50-r.a_w).abs()/r.a_w < 0.05 && (r.a_w100-r.a_w50).abs()/r.a_w50 < 0.05 ) { return false; } }
    true
}
fn k0b(seeds:&[u64],b:f64,w:usize)->(f64,f64,f64,bool){
    let mut cov=0.0;let mut con=0.0;let mut cn=0usize;let mut tn=0usize;let mut af=0.0;let mut asv=0.0;let mut nf=0usize;let mut ns=0usize;
    for &s in seeds { let r=run_0f(s,b,w); cov+=r.cov;con+=r.con;cn+=r.con_n;tn+=r.tgt_n; af+=r.a_w; asv+=r.a_w100; nf+=1; ns+=1; }
    let _=(af,asv,nf,ns);
    let cov=cov/tn.max(1) as f64; let con=con/cn.max(1) as f64;
    // drift: average of the per-seed drift
    let mut dr=0.0; for &s in seeds { dr+=run_0f(s,b,w).drift; }
    let drift=dr/seeds.len() as f64;
    let pass=cov>=0.20 && con>=2.0 && drift<0.15;
    (cov,con,drift,pass)
}

fn main(){
    let train:Vec<u64>=(601..=612).collect(); let test:Vec<u64>=(501..=512).collect();
    println!("=== Stage 0f K0 calibration (pre-reg v1.0) ===");
    let ws=[0usize,50,100,150,200,300]; let bs=[0.5f64,1.0,1.5,2.0,3.0];
    let mut selected:Option<(f64,usize)>=None;
    for &b in &bs {
        let mut w_sel:Option<usize>=None;
        for &w in &ws { if k0a_all(&train,b,w) { w_sel=Some(w); break; } }
        match w_sel {
            Some(w) => { let (cov,con,drift,pass)=k0b(&train,b,w); println!("baseline {:.2} W={:<3} K0a=PASS  K0b cov={:.4} con={:.4} drift={:.4} pass={}",b,w,cov,con,drift,pass); if pass && selected.is_none() { selected=Some((b,w)); } }
            None => println!("baseline {:.2} W=NONE (no stationarity) -> baseline unusable",b),
        }
    }
    match selected {
        Some((b,w)) => {
            let (cov,con,drift,pass)=k0b(&test,b,w);
            println!("\nSELECTED baseline={:.2} W={} (frozen)\nTEST cov={:.4} con={:.4} drift={:.4} gate={}",b,w,cov,con,drift,pass);
            if !pass { println!("TEST GATE FAIL -> Stage 0f VOID"); }
        }
        None => println!("\nNO BASELINE PASSES K0a+K0b -> Stage 0f VOID (no tuning)"),
    }
}
