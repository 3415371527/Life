//! ③c cap 剂量配对主实验（v5 主判据的专用最小实现）。
//!
//! 只回答一个主问题：同一输入、同一 seed 下，收紧消费 cap（1.5 vs 2.0）是否提升
//! P1/P2 空间的二阶记忆容量 QMC？
//!
//! 为满足 codex v4 的 L4（共享基/共享归一化/配对 null）：
//!   - 两臂在同一进程内跑，s 与世界 RNG seed 完全相同；
//!   - PCA 只在参考臂（cap=2.0）train 上拟合一次，两臂投影到同一基；
//!   - 所有特征的标准化学系统计只取参考臂 train，应用到两臂（不做逐臂归一化）；
//!   - QMC 目标对 taps 的残余化系数只拟合一次（taps 与目标两臂完全相同）；
//!   - 置换 null 与循环移位 null 的每个 draw 同时作用于两臂 → Δ 的配对 null。
//!
//! 跑法：
//!   cargo run --release --bin metabolic_cap_dose -- --seed 101 --amp 5 --p 0.1 --base 0.5 --cap-ref 2.0 --cap-test 1.5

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
const DS: usize = 16;
const FDIM: usize = DS * DS * 2;

#[derive(Clone, Copy)]
struct Cell { has_r1: bool, has_r2: bool, alive: bool }

struct World {
    r: Vec<f64>, p1: Vec<f64>, p2: Vec<f64>, cells: Vec<Cell>, rng: SplitMix64, cap: f64,
    sat_events: u64, consume_sum: f64, cell_ticks: u64,
}

fn diffuse(f: &mut [f64], diff: f64) {
    let old = f.to_vec();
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
    fn new(seed: u64, cap: f64) -> World {
        let mut w = World {
            r: vec![0.0; N], p1: vec![0.0; N], p2: vec![0.0; N],
            cells: vec![Cell { has_r1: true, has_r2: true, alive: false }; N],
            rng: SplitMix64::new(seed), cap, sat_events: 0, consume_sum: 0.0, cell_ticks: 0,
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
            if self.r[i] > self.cap { self.sat_events += 1; }
            let u = self.r[i].min(self.cap);
            self.consume_sum += u;
            self.cell_ticks += 1;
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
    fn spatial_state(&self) -> Vec<f64> {
        let mut out = vec![0.0f64; FDIM];
        let block = GRID / DS;
        for bz in 0..DS { for bx in 0..DS {
            let mut s1 = 0.0; let mut s2 = 0.0;
            for dz in 0..block { for dx in 0..block {
                let i = (bz*block+dz)*GRID + (bx*block+dx);
                s1 += self.p1[i]; s2 += self.p2[i];
            }}
            let idx = bz*DS+bx;
            out[idx] = s1 / (block*block) as f64;
            out[DS*DS + idx] = s2 / (block*block) as f64;
        }}
        out
    }
    fn summary(&self) -> Vec<f64> {
        vec![
            self.p1.iter().sum::<f64>(),
            self.p2.iter().sum::<f64>(),
            self.cells.iter().filter(|c| c.alive).count() as f64,
        ]
    }
}

// ---- 数值工具 ----
fn fit_std(x: &[Vec<f64>]) -> (Vec<f64>, Vec<f64>) {
    let n = x.len(); let k = x[0].len();
    let mut mean = vec![0.0f64; k]; let mut var = vec![0.0f64; k];
    for row in x { for a in 0..k { mean[a] += row[a]; } }
    for a in 0..k { mean[a] /= n as f64; }
    for row in x { for a in 0..k { let d = row[a]-mean[a]; var[a] += d*d; } }
    for a in 0..k { var[a] = (var[a]/n as f64).sqrt().max(1e-9); }
    (mean, var)
}
fn apply_std(x: &[Vec<f64>], mean: &[f64], std: &[f64]) -> Vec<Vec<f64>> {
    let k = mean.len();
    x.iter().map(|row| { let mut o=vec![0.0;k]; for a in 0..k { o[a]=(row[a]-mean[a])/std[a]; } o }).collect()
}
fn gram(x: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let d = x[0].len();
    let mut g = vec![vec![0.0f64; d]; d];
    for row in x {
        for a in 0..d { let va=row[a]; if va==0.0 {continue;} let ra=&mut g[a]; for b in a..d { ra[b]+=va*row[b]; } }
    }
    for a in 0..d { for b in 0..a { g[a][b]=g[b][a]; } }
    g
}
fn xty(x: &[Vec<f64>], y: &[f64]) -> Vec<f64> {
    let d = x[0].len(); let mut v = vec![0.0f64; d];
    for (row,&yy) in x.iter().zip(y) { for a in 0..d { v[a]+=row[a]*yy; } }
    v
}
fn solve(g: &[Vec<f64>], b: &[f64], lambda: f64) -> Vec<f64> {
    let k = b.len();
    let mut aug: Vec<Vec<f64>> = (0..k).map(|a| { let mut r=g[a].clone(); r[a]+=lambda; r.push(b[a]); r }).collect();
    for c in 0..k {
        let mut piv=c;
        for r in (c+1)..k { if aug[r][c].abs()>aug[piv][c].abs() { piv=r; } }
        aug.swap(c,piv);
        if aug[c][c].abs()<1e-12 { continue; }
        for r in (c+1)..k { let f=aug[r][c]/aug[c][c]; if f!=0.0 { for cc in c..=k { aug[r][cc]-=f*aug[c][cc]; } } }
    }
    let mut w=vec![0.0f64;k];
    for c in (0..k).rev() {
        if aug[c][c].abs()<1e-12 { continue; }
        let mut s=aug[c][k]; for cc in (c+1)..k { s-=aug[c][cc]*w[cc]; }
        w[c]=s/aug[c][c];
    }
    w
}
fn predict(x: &[Vec<f64>], w: &[f64]) -> Vec<f64> {
    let d=w.len();
    x.iter().map(|row| { let mut s=0.0; for a in 0..d { s+=row[a]*w[a]; } s }).collect()
}
fn r2(y: &[f64], pred: &[f64]) -> f64 {
    let n=y.len(); let my=y.iter().sum::<f64>()/n as f64;
    let mut sst=0.0; let mut sse=0.0;
    for i in 0..n { sst+=(y[i]-my).powi(2); sse+=(y[i]-pred[i]).powi(2); }
    if sst<1e-12 { 0.0 } else { 1.0-sse/sst }
}
fn pca_fit(x: &[Vec<f64>], k_pcs: usize) -> (Vec<f64>, Vec<Vec<f64>>, Vec<f64>, f64) {
    let n=x.len(); let d=x[0].len();
    let mut mean=vec![0.0f64;d];
    for row in x { for a in 0..d { mean[a]+=row[a]; } }
    for a in 0..d { mean[a]/=n as f64; }
    let mut cov=vec![vec![0.0f64;d];d];
    for row in x {
        for a in 0..d {
            let da=row[a]-mean[a]; if da==0.0 {continue;}
            let ra=&mut cov[a];
            for b in a..d { ra[b]+=da*(row[b]-mean[b]); }
        }
    }
    for a in 0..d { for b in 0..a { cov[a][b]=cov[b][a]; } }
    for a in 0..d { for b in 0..d { cov[a][b]/=n as f64; } }
    let mut rng=SplitMix64::new(2024);
    let mut v: Vec<Vec<f64>>=Vec::with_capacity(k_pcs);
    for k in 0..k_pcs {
        let mut vec: Vec<f64>=(0..d).map(|_| rng.next()-0.5).collect();
        for _ in 0..100 {
            for j in 0..k { let dot=vec.iter().zip(&v[j]).map(|(a,b)| a*b).sum::<f64>(); for a in 0..d { vec[a]-=dot*v[j][a]; } }
            let mut nv=vec![0.0f64;d];
            for a in 0..d { let mut s=0.0; for b in 0..d { s+=cov[a][b]*vec[b]; } nv[a]=s; }
            let norm=nv.iter().map(|x| x*x).sum::<f64>().sqrt();
            if norm<1e-12 { break; }
            for a in 0..d { nv[a]/=norm; }
            vec=nv;
        }
        v.push(vec);
    }
    let mut eig=vec![0.0f64;k_pcs];
    for (k,vec) in v.iter().enumerate() {
        let mut cv=vec![0.0f64;d];
        for a in 0..d { let mut s=0.0; for b in 0..d { s+=cov[a][b]*vec[b]; } cv[a]=s; }
        eig[k]=vec.iter().zip(&cv).map(|(a,b)| a*b).sum::<f64>();
    }
    let trace: f64=(0..d).map(|i| cov[i][i]).sum::<f64>().max(1e-12);
    let cum: Vec<f64>=eig.iter().scan(0.0,|acc,&e|{*acc+=e;Some(*acc/trace)}).collect();
    let mut max_res=0.0f64;
    for k in 0..k_pcs.min(10) {
        let mut cv=vec![0.0f64;d];
        for a in 0..d { let mut s=0.0; for b in 0..d { s+=cov[a][b]*v[k][b]; } cv[a]=s; }
        let res: f64=cv.iter().zip(&v[k]).map(|(a,b)| (a-eig[k]*b).powi(2)).sum::<f64>().sqrt()/eig[k].abs().max(1e-12);
        if res>max_res { max_res=res; }
    }
    (mean,v,cum,max_res)
}
fn pca_apply(x: &[Vec<f64>], mean: &[f64], v: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let d=mean.len(); let k=v.len();
    x.iter().map(|row| { let mut o=vec![0.0;k]; for a in 0..k { let mut s=0.0; for b in 0..d { s+=(row[b]-mean[b])*v[a][b]; } o[a]=s; } o }).collect()
}

struct ArmData { spatial: Vec<Vec<f64>>, summary: Vec<Vec<f64>>, sat: f64, alive_tr: f64, alive_te: f64, alive_sd: f64, mean_u: f64, r_mean: f64, r_max: f64, r_p50: f64, r_p90: f64, r_p99: f64, p1_drift: f64, p2_drift: f64 }

fn linear_reservoir(r: &[f64]) -> Vec<Vec<f64>> {
    let k = FDIM;
    let mut gamma = vec![0.0f64; k];
    for i in 0..k {
        let u = i as f64 / (k-1) as f64;
        let decay = 0.15_f64 * (0.001_f64/0.15_f64).powf(u);
        gamma[i] = 1.0 - decay;
    }
    let mut x = vec![0.0f64; k];
    let mut out = Vec::with_capacity(r.len());
    for &rt in r {
        for i in 0..k { x[i] = gamma[i]*x[i] + (1.0-gamma[i])*rt; }
        out.push(x.clone());
    }
    out
}

fn run_arm(seed: u64, cap: f64, r: &[f64], washout: usize, split: usize, t_total: usize) -> ArmData {
    let mut w=World::new(seed,cap);
    let mut spatial=Vec::with_capacity(t_total);
    let mut summary=Vec::with_capacity(t_total);
    let mut sat_tr=0u64; let mut sat_te=0u64; let mut cell_tr=0u64; let mut cell_te=0u64;
    let mut alive_s=vec![0usize;t_total];
    for t in 0..t_total {
        let s0=w.sat_events;
        w.tick(r[t]);
        let alive=w.alive();
        alive_s[t]=alive;
        if t>=washout {
            let dsat=w.sat_events-s0;
            if t<split { sat_tr+=dsat; cell_tr+=alive as u64; } else { sat_te+=dsat; cell_te+=alive as u64; }
        }
        spatial.push(w.spatial_state());
        summary.push(w.summary());
    }
    // mean_u 用参考定义：在本臂最后一个 tick 的消耗近似无法直接拿；用 sat/cell 与场增量近似不必要。
    // 改为在 World 内不存 u；这里用 P 场总量/总细胞/时间 的粗略代理，仅报告用。
    let mean_u=w.consume_sum / w.cell_ticks.max(1) as f64;
    let meanp=|col:usize,a:usize,b:usize| summary[a..b].iter().map(|r| r[col]).sum::<f64>()/(b-a) as f64;
    let p1_drift=(meanp(0,split,t_total)-meanp(0,washout,split)).abs()/meanp(0,washout,split).abs().max(1e-9);
    let p2_drift=(meanp(1,split,t_total)-meanp(1,washout,split)).abs()/meanp(1,washout,split).abs().max(1e-9);
    let r_mean=w.r.iter().sum::<f64>()/N as f64;
    let r_max=w.r.iter().cloned().fold(0.0,f64::max);
    let mut rr=w.r.clone(); rr.sort_by(|a,b| a.partial_cmp(b).unwrap());
    let rq=|q:f64| rr[((rr.len()-1) as f64*q) as usize];
    let (r_p50,r_p90,r_p99)=(rq(0.50),rq(0.90),rq(0.99));
    let mean_alive=|a:usize,b:usize| alive_s[a..b].iter().sum::<usize>() as f64/(b-a) as f64;
    let atr=mean_alive(washout,split); let ate=mean_alive(split,t_total);
    let sd=(alive_s[washout..].iter().map(|&v|(v as f64-atr).powi(2)).sum::<f64>()/(t_total-washout) as f64).sqrt();
    let sat=(sat_tr+sat_te) as f64/(cell_tr+cell_te).max(1) as f64;
    ArmData{spatial,summary,sat,alive_tr:atr,alive_te:ate,alive_sd:sd,mean_u,r_mean,r_max,r_p50,r_p90,r_p99,p1_drift,p2_drift}
}

fn main() {
    let get=|k:&str,d:f64|->f64{ std::env::args().position(|a|a==k).and_then(|i|std::env::args().nth(i+1)).and_then(|s|s.parse().ok()).unwrap_or(d) };
    let seed=get("--seed",101.0) as u64;
    let amp=get("--amp",5.0);
    let base=get("--base",0.5);
    let p=get("--p",0.1);
    let cap_ref=get("--cap-ref",2.0);
    let cap_test=get("--cap-test",1.5);
    let t_total=get("--ticks",24000.0) as usize;
    let lambda=get("--lambda",1.0);
    let washout=4000; let split=washout+(t_total-washout)/2; let n_tr=split-washout;

    // 同一 seed 同一 s；两臂共享世界 RNG seed
    let mut irng=SplitMix64::new(12345 ^ seed.wrapping_mul(0x9E3779B97F4A7C15));
    let mut s=Vec::with_capacity(t_total);
    for _ in 0..t_total { s.push(if irng.next()<p {1.0} else {0.0}); }
    let r: Vec<f64>=s.iter().map(|&b| base+amp*b).collect();

    let ref_arm=run_arm(seed,cap_ref,&r,washout,split,t_total);
    let test_arm=run_arm(seed,cap_test,&r,washout,split,t_total);

    let idx: Vec<usize>=(washout..t_total).collect();
    let sub=|src:&[Vec<f64>]|->Vec<Vec<f64>>{ idx.iter().map(|&t|src[t].clone()).collect() };
    let sp_ref=sub(&ref_arm.spatial); let sp_test=sub(&test_arm.spatial);
    let su_ref=sub(&ref_arm.summary); let su_test=sub(&test_arm.summary);

    // PCA 只在参考臂 train 拟合，两臂共享
    let (pm,pv,cum,pres)=pca_fit(&sp_ref[..n_tr],10);
    let sp_ref_10=pca_apply(&sp_ref,&pm,&pv);
    let sp_test_10=pca_apply(&sp_test,&pm,&pv);

    // 特征集：name -> (ref raw, test raw)。标准化只用 ref train 统计，应用到两臂
    let mut feats: Vec<(&'static str, Vec<Vec<f64>>, Vec<Vec<f64>>)> = Vec::new();
    feats.push(("sp10", sp_ref_10, sp_test_10));
    feats.push(("summary3", su_ref.clone(), su_test.clone()));
    let ptot=|u:&Vec<Vec<f64>>|->Vec<Vec<f64>>{ u.iter().map(|x|vec![x[0],x[1]]).collect() };
    let alive=|u:&Vec<Vec<f64>>|->Vec<Vec<f64>>{ u.iter().map(|x|vec![x[2]]).collect() };
    feats.push(("p_tot", ptot(&su_ref), ptot(&su_test)));
    feats.push(("alive", alive(&su_ref), alive(&su_test)));

    let mut sets: Vec<(&'static str, Vec<Vec<f64>>, Vec<Vec<f64>>, Vec<Vec<f64>>, Vec<Vec<f64>>)> = Vec::new();
    for (nm, a, b) in feats {
        let (m,st)=fit_std(&a[..n_tr]);
        let atr=apply_std(&a, &m, &st); let btr=apply_std(&b, &m, &st);
        sets.push((nm, atr[..n_tr].to_vec(), atr[n_tr..].to_vec(), btr[..n_tr].to_vec(), btr[n_tr..].to_vec()));
    }

    // taps + 残余化（两臂完全相同：同一 s）
    let taps_all: Vec<Vec<f64>>=idx.iter().map(|&t| (0..25).map(|k| if t>=k {s[t-k]} else {0.0}).collect()).collect();
    let (tm,ts)=fit_std(&taps_all[..n_tr]);
    let taps_tr=apply_std(&taps_all[..n_tr],&tm,&ts);
    let taps_te=apply_std(&taps_all[n_tr..],&tm,&ts);
    let taps_g=gram(&taps_tr);
    let resid_l=|y_tr:&[f64],y_te:&[f64],lam:f64|->(Vec<f64>,Vec<f64>){
        let my=y_tr.iter().sum::<f64>()/y_tr.len() as f64;
        let yc: Vec<f64>=y_tr.iter().map(|v|v-my).collect();
        let b=xty(&taps_tr,&yc); let w=solve(&taps_g,&b,lam);
        let ptr=predict(&taps_tr,&w); let pte=predict(&taps_te,&w);
        (y_tr.iter().zip(&ptr).map(|(a,b)|a-b-my).collect(), y_te.iter().zip(&pte).map(|(a,b)|a-b-my).collect())
    };

    // 线性控制：lr 与 taps 两臂完全相同（同一 r / s），Δ 应≈0
    let lr_all=linear_reservoir(&r);
    let lr_sub=sub(&lr_all);
    let (lm,ls)=fit_std(&lr_sub[..n_tr]);
    let lr_tr=apply_std(&lr_sub[..n_tr],&lm,&ls);
    let lr_te=apply_std(&lr_sub[n_tr..],&lm,&ls);
    sets.push(("lr", lr_tr.clone(), lr_te.clone(), lr_tr, lr_te));
    sets.push(("taps", taps_tr.clone(), taps_te.clone(), taps_tr.clone(), taps_te.clone()));

    // 300 个 lag 对的目标（两臂共享）
    let mu=p;
    let mut pairs: Vec<(usize,usize,Vec<f64>,Vec<f64>)>=Vec::new();
    for k in 0..=24usize { for l in (k+1)..=24usize {
        let f=|&t:&usize|(s[t-k]-mu)*(s[t-l]-mu);
        let tr0: Vec<f64>=idx[..n_tr].iter().map(f).collect();
        let te0: Vec<f64>=idx[n_tr..].iter().map(f).collect();
        let (tr,te)=resid_l(&tr0,&te0,lambda);
        pairs.push((k,l,tr,te));
    }}

    // 每臂每特征集的 QMC + 预测（用于 null）
    struct Qmc { name:&'static str, tot:f64, preds:Vec<Vec<f64>> }
    let eval_arm=|xtr:&[Vec<f64>], xte:&[Vec<f64>]|->Qmc{
        let g=gram(xtr);
        let mut tot=0.0; let mut preds=Vec::with_capacity(pairs.len());
        for (_k,_l,tr,te) in &pairs {
            let my=tr.iter().sum::<f64>()/tr.len() as f64;
            let yc: Vec<f64>=tr.iter().map(|v|v-my).collect();
            let b=xty(xtr,&yc); let w=solve(&g,&b,lambda);
            let pred: Vec<f64>=predict(xte,&w).iter().map(|p|p+my).collect();
            tot+=r2(te,&pred).max(0.0);
            preds.push(pred);
        }
        Qmc{name:"",tot,preds}
    };

    let n_test=idx.len()-n_tr;
    let n_perm=get("--perms",1000.0) as usize;
    let n_shift=get("--shifts",1000.0) as usize;

    println!("CAPDOSE seed={} amp={} base={} p={} cap_ref={} cap_test={}", seed,amp,base,p,cap_ref,cap_test);
    println!("DIAG ref: sat={:.4} alive_tr={:.1} alive_te={:.1} sd={:.1} mean_u={:.4} r_mean={:.2} r_max={:.1} r_p50={:.2} r_p90={:.2} r_p99={:.2} p1_drift={:.3} p2_drift={:.3}",
        ref_arm.sat, ref_arm.alive_tr, ref_arm.alive_te, ref_arm.alive_sd, ref_arm.mean_u, ref_arm.r_mean, ref_arm.r_max, ref_arm.r_p50, ref_arm.r_p90, ref_arm.r_p99, ref_arm.p1_drift, ref_arm.p2_drift);
    println!("DIAG test: sat={:.4} alive_tr={:.1} alive_te={:.1} sd={:.1} mean_u={:.4} r_mean={:.2} r_max={:.1} r_p50={:.2} r_p90={:.2} r_p99={:.2} p1_drift={:.3} p2_drift={:.3}",
        test_arm.sat, test_arm.alive_tr, test_arm.alive_te, test_arm.alive_sd, test_arm.mean_u, test_arm.r_mean, test_arm.r_max, test_arm.r_p50, test_arm.r_p90, test_arm.r_p99, test_arm.p1_drift, test_arm.p2_drift);
    println!("PCA cum@10={:.3} conv_res={:.2e}", cum[9].min(1.0), pres);

    let mut out: Vec<(String,f64)>=Vec::new();
    for (nm, ref_tr, ref_te, test_tr, test_te) in &sets {
        let qa=eval_arm(ref_tr, ref_te);
        let qb=eval_arm(test_tr, test_te);
        // 配对 null：同一 draw 同时作用于两臂
        let mut rng=SplitMix64::new(4242+seed);
        let mut perm: Vec<usize>=(0..n_test).collect();
        let mut nd_a=Vec::with_capacity(n_perm); let mut nd_b=Vec::with_capacity(n_perm);
        for _ in 0..n_perm {
            for i in (1..n_test).rev(){ let j=(rng.next()*(i+1) as f64) as usize; perm.swap(i,j); }
            let mut ta=0.0; let mut tb=0.0;
            for pi in 0..pairs.len() {
                let te=&pairs[pi].3;
                let yp: Vec<f64>=perm.iter().map(|&i|te[i]).collect();
                ta+=r2(&yp,&qa.preds[pi]).max(0.0);
                tb+=r2(&yp,&qb.preds[pi]).max(0.0);
            }
            nd_a.push(ta); nd_b.push(tb);
        }
        let mean=|v:&Vec<f64>| v.iter().sum::<f64>()/v.len() as f64;
        let pct=|v:&mut Vec<f64>,q:f64|{ v.sort_by(|a,b|a.partial_cmp(b).unwrap()); v[((v.len() as f64)*q) as usize] };
        let ma=mean(&nd_a); let mb=mean(&nd_b);
        let p99a=pct(&mut nd_a.clone(),0.99); let p99b=pct(&mut nd_b.clone(),0.99);
        // 平移 null（配对）：同一 offset 同时作用于两臂
        let mut srng=SplitMix64::new(8181+seed);
        let mut sa=Vec::with_capacity(n_shift); let mut sb=Vec::with_capacity(n_shift);
        for _ in 0..n_shift {
            let off=1+(srng.next()*(n_test-1) as f64) as usize;
            let mut ta=0.0; let mut tb=0.0;
            for pi in 0..pairs.len() {
                let te=&pairs[pi].3;
                let yp: Vec<f64>=(0..n_test).map(|i|te[(i+off)%n_test]).collect();
                ta+=r2(&yp,&qa.preds[pi]).max(0.0);
                tb+=r2(&yp,&qb.preds[pi]).max(0.0);
            }
            sa.push(ta); sb.push(tb);
        }
        let spa=pct(&mut sa.clone(),0.99); let spb=pct(&mut sb.clone(),0.99);
        // Δ 的配对 null：同一 draw 的 Δ；主统计量去偏后用中心化 null 比较
        let dpa: Vec<f64>=nd_b.iter().zip(&nd_a).map(|(b,a)| b-a).collect();
        let dsa: Vec<f64>=sb.iter().zip(&sa).map(|(b,a)| b-a).collect();
        let dmean=mean(&dpa); let dsmean=mean(&dsa);
        let dp_c: Vec<f64>=dpa.iter().map(|x| x-dmean).collect();
        let ds_c: Vec<f64>=dsa.iter().map(|x| x-dsmean).collect();
        let mut dp_sorted=dp_c.clone(); dp_sorted.sort_by(|a,b|a.partial_cmp(b).unwrap());
        let mut ds_sorted=ds_c.clone(); ds_sorted.sort_by(|a,b|a.partial_cmp(b).unwrap());
        let delta=qb.tot-qa.tot;
        let delta_debias=(qb.tot-mb)-(qa.tot-ma);
        let p_perm=dp_sorted.iter().filter(|&&x| x>=delta_debias).count() as f64 / n_perm as f64;
        let p_shift=ds_sorted.iter().filter(|&&x| x>=delta_debias).count() as f64 / n_shift as f64;
        let dsd=(dp_c.iter().map(|x|x*x).sum::<f64>()/n_perm as f64).sqrt().max(1e-12);
        let z=delta_debias/dsd;
        println!("QMC {:<8} ref={:.4} test={:.4} nullmean_ref={:.4} nullmean_test={:.4} shift99_ref={:.4} shift99_test={:.4} delta={:.4} delta_debias={:.4} dnull_mean={:.4} p_perm={:.4} p_shift={:.4} z={:.2}",
            nm, qa.tot, qb.tot, ma, mb, spa, spb, delta, delta_debias, dmean, p_perm, p_shift, z);
        out.push((format!("qmc_{}",nm), qa.tot));
        out.push((format!("qmcT_{}",nm), qb.tot));
        out.push((format!("nullmean_{}",nm), ma));
        out.push((format!("nullmeanT_{}",nm), mb));
        out.push((format!("shift99_{}",nm), spa));
        out.push((format!("shift99T_{}",nm), spb));
        out.push((format!("delta_{}",nm), delta));
        out.push((format!("delta_debias_{}",nm), delta_debias));
        out.push((format!("p_perm_{}",nm), p_perm));
        out.push((format!("p_shift_{}",nm), p_shift));
        out.push((format!("z_{}",nm), z));
    }
    // λ 敏感性（仅报告；主判读固定 λ=1）
    println!("\nLAMBDA scan sp10 (QMC, report only):");
    {
        let (_, rtr, rte, ttr, tte) = &sets[0];
        let ga=gram(rtr); let gb=gram(ttr);
        let eval_g=|g:&Vec<Vec<f64>>, xtr:&[Vec<f64>], xte:&[Vec<f64>], ytr:&[f64], yte:&[f64], lam:f64|->f64{
            let my=ytr.iter().sum::<f64>()/ytr.len() as f64;
            let yc: Vec<f64>=ytr.iter().map(|v|v-my).collect();
            let b=xty(xtr,&yc); let w=solve(g,&b,lam);
            let pred: Vec<f64>=predict(xte,&w).iter().map(|p|p+my).collect();
            r2(yte,&pred)
        };
        for lam in [0.1f64, 1.0, 10.0] {
            let mut qa=0.0f64; let mut qb=0.0f64;
            for k in 0..=24usize { for l in (k+1)..=24usize {
                let f=|&t:&usize|(s[t-k]-mu)*(s[t-l]-mu);
                let tr0: Vec<f64>=idx[..n_tr].iter().map(f).collect();
                let te0: Vec<f64>=idx[n_tr..].iter().map(f).collect();
                let (tr,te)=resid_l(&tr0,&te0,lam);
                qa+=eval_g(&ga,rtr,rte,&tr,&te,lam).max(0.0);
                qb+=eval_g(&gb,ttr,tte,&tr,&te,lam).max(0.0);
            }}
            println!("LAMBDA lam={} ref={:.4} test={:.4} delta={:.4}", lam, qa, qb, qb-qa);
        }
    }

    out.push(("seed".to_string(), seed as f64));
    out.push(("cap_ref".to_string(), cap_ref));
    out.push(("cap_test".to_string(), cap_test));
    out.push(("amp".to_string(), amp));
    print!("KEY");
    for (k,v) in &out { print!(" {}={:.6}", k, v); }
    println!();
}
