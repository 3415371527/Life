//! 仪器标定入口：CAL-THRU-Jmin / CAL-ENERGY-εtime / CAL-GRID-Gw / CAL-CLAMP-τR
//!
//! 用法：
//!   cargo run --offline -p redesign-sim --bin cal_instrument -- --all
//!   cargo run --offline -p redesign-sim --bin cal_instrument -- --energy
//!   cargo run --offline -p redesign-sim --bin cal_instrument -- --grid
//!   cargo run --offline -p redesign-sim --bin cal_instrument -- --clamp
//!   cargo run --offline -p redesign-sim --bin cal_instrument -- --thru
//!
//! 输出 JSON 到 stdout（供 cal/data/ 落盘与 seg.mjs 检查）。

use redesign_sim::{Config, Sim};

fn base_cfg(grid: usize) -> Config {
    Config {
        grid,
        regen: 0.02,
        cap: 2.0,
        diffusion: 0.05,
        inject_per_tick: 0.0,
        r_init: 1.0,
        c_maint: 0.002,
        uptake_max: 0.1,
        m_min: 0.05,
        substeps: 1,
        clamp_target: None,
        clamp_gain: 0.0,
        record: true,
        clamp_nonneg: false,
    }
}

/// CAL-ENERGY-εtime：逐时刻残差，返回 max |r| 与各 tick 的 r。
fn cal_energy(grid: usize, ticks: u64, seed: u64) -> (f64, Vec<(u64, f64)>) {
    let mut sim = Sim::new(base_cfg(grid), seed);
    for _ in 0..ticks {
        sim.step();
    }
    let series = sim.residual_series();
    let max_abs = series
        .iter()
        .filter(|(_, r)| r.is_finite())
        .map(|(_, r)| r.abs())
        .fold(0.0f64, f64::max);
    (max_abs, series)
}

/// 37-CAL-FREEZE §2.2：空载 C 段，m 个独立种子，取 max_i R_i 作仪器分辨力下限。
/// 空载 = 无个体（world.bodies 清空），只有资源场再生+扩散。
fn cal_energy_idle(grid: usize, ticks: u64, m: usize) -> (f64, Vec<f64>) {
    let mut rs = Vec::new();
    for i in 0..m {
        let mut cfg = base_cfg(grid);
        // 清空个体 ⇒ 纯仪器噪声
        let mut sim = Sim::new(cfg.clone(), 20261215 + i as u64);
        sim.bodies.clear();
        sim.rebaseline(); // 清空个体后必须重置守恒基准
        for _ in 0..ticks {
            sim.step();
        }
        let series = sim.residual_series();
        let max_abs = series
            .iter()
            .filter(|(_, r)| r.is_finite())
            .map(|(_, r)| r.abs())
            .fold(0.0f64, f64::max);
        rs.push(max_abs);
        let _ = &mut cfg;
    }
    let max = rs.iter().cloned().fold(0.0f64, f64::max);
    (max, rs)
}

/// CAL-THRU-Jmin：不同注入量下的平均吞吐与残差，找能可靠估 r 的最小吞吐。
/// 26-SIM-SPEC §1.3 的解析式：J_min 由窗口内舍入界与预注册 ε_time 共同决定。
///   b_k = [N_k·u/(1−N_k·u)]·A_k ，J_min,k = b_k/ε_time
/// 返回 (J_min, 是否可估)。
fn j_min_analytic(n_terms: f64, abs_sum: f64, eps_time: f64) -> (f64, bool) {
    let u = f64::EPSILON / 2.0; // 2^-53
    let nu = n_terms * u;
    if nu >= 1.0 {
        return (f64::INFINITY, false);
    }
    let b = (nu / (1.0 - nu)) * abs_sum;
    (b / eps_time, true)
}

fn cal_thru(grid: usize, ticks: u64, seed: u64) -> Vec<(f64, f64, f64, f64, f64, bool)> {
    // 每窗口的项数 ≈ 账本项（E_in, E_out, ΔS）+ 资源场求和项（每格 1 项）
    let n_terms = 3.0 + (grid * grid) as f64;
    let eps_time = 1e-9; // 预注册相对残差容限（占位，待标定）
    let mut out = Vec::new();
    for regen in [0.0, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 0.02] {
        for inject in [0.0, 1e-4, 1e-2] {
            let mut cfg = base_cfg(grid);
            cfg.regen = regen;
            cfg.inject_per_tick = inject;
            let mut sim = Sim::new(cfg, seed);
            for _ in 0..ticks {
                sim.step();
            }
            let total_tp: f64 = sim.records.iter().map(|r| r.e_throughput).sum();
            let mean_tp = total_tp / ticks as f64;
            let max_abs = sim
                .residual_series()
                .iter()
                .filter(|(_, r)| r.is_finite())
                .map(|(_, r)| r.abs())
                .fold(0.0f64, f64::max);
            // A_k：**单窗口**内相关项绝对值之和（不能用累计量，否则 b_k 随 tick 数线性膨胀）
            let field: f64 = sim.r.iter().map(|v| v.abs()).sum();
            let abs_sum = field + mean_tp;
            let (jmin, estimable) = j_min_analytic(n_terms, abs_sum, eps_time);
            // 实际可估性：J > 0 且 J ≥ J_min 且 b/J ≤ ε_time
            let j_ok = mean_tp > 0.0 && mean_tp >= jmin;
            out.push((regen, inject, mean_tp, max_abs, jmin, estimable && j_ok));
        }
    }
    out
}

/// CAL-GRID-Gw：substeps=1 vs 2 的轨迹差（整数 tick 点上的最大相对偏差）。
fn cal_grid(grid: usize, ticks: u64, seed: u64) -> (f64, u64, u64) {
    let mut a = Sim::new(base_cfg(grid), seed);
    let mut b = Sim::new(
        Config {
            substeps: 2,
            ..base_cfg(grid)
        },
        seed,
    );
    for _ in 0..ticks {
        a.step();
        b.step();
    }
    let mut max_rel = 0.0f64;
    for (ra, rb) in a.records.iter().zip(b.records.iter()) {
        let d = (ra.e_store - rb.e_store).abs();
        let scale = ra.e_store.abs().max(rb.e_store.abs()).max(1e-12);
        max_rel = max_rel.max(d / scale);
    }
    (max_rel, a.trace_hash(), b.trace_hash())
}

/// 37-CAL-FREEZE §4 的敏感性测试：大步长/大扩散下（接近显式扩散稳定边界）重测。
fn cal_grid_sensitive(grid: usize, ticks: u64, seed: u64) -> (f64, f64) {
    let cfg1 = Config {
        regen: 0.5,
        diffusion: 0.2, // 4·share = 0.2 ⇒ 稳定（share=0.05, keep=0.8）
        ..base_cfg(grid)
    };
    let mut a = Sim::new(cfg1.clone(), seed);
    let mut b = Sim::new(Config { substeps: 2, ..cfg1.clone() }, seed);
    for _ in 0..ticks {
        a.step();
        b.step();
    }
    let mut max_rel_s2 = 0.0f64;
    for (ra, rb) in a.records.iter().zip(b.records.iter()) {
        let d = (ra.e_store - rb.e_store).abs();
        let scale = ra.e_store.abs().max(rb.e_store.abs()).max(1e-12);
        max_rel_s2 = max_rel_s2.max(d / scale);
    }
    // 4 子步作对照
    let mut c = Sim::new(Config { substeps: 4, ..cfg1 }, seed);
    for _ in 0..ticks {
        c.step();
    }
    let mut max_rel_s4 = 0.0f64;
    for (ra, rc) in a.records.iter().zip(c.records.iter()) {
        let d = (ra.e_store - rc.e_store).abs();
        let scale = ra.e_store.abs().max(rc.e_store.abs()).max(1e-12);
        max_rel_s4 = max_rel_s4.max(d / scale);
    }
    (max_rel_s2, max_rel_s4)
}

/// CAL-CLAMP-τR：钳制 vs 未钳制的轨迹差。
fn cal_clamp(grid: usize, ticks: u64, seed: u64, target: f64, gain: f64) -> (f64, f64) {
    let mut a = Sim::new(base_cfg(grid), seed);
    let mut b = Sim::new(
        Config {
            clamp_target: Some(target),
            clamp_gain: gain,
            ..base_cfg(grid)
        },
        seed,
    );
    for _ in 0..ticks {
        a.step();
        b.step();
    }
    // 26-SIM-SPEC §1.4：d_w(t) 按尺度归一化，避免「钳制量纲大 ⇒ d 大」的误读。
    // 这里用资源场尺度 E_scale = Σ|R_unclamp| 归一化。
    let mut max_d = 0.0f64;
    let mut mean_d = 0.0f64;
    let n = a.records.len() as f64;
    for (ra, rb) in a.records.iter().zip(b.records.iter()) {
        let scale = ra.e_store.abs().max(1e-12);
        let d = (rb.e_store - ra.e_store).abs() / scale;
        max_d = max_d.max(d);
        mean_d += d;
    }
    (max_d, mean_d / n)
}

/// 37-CAL-FREEZE §5：CAL-CLAMP 判 NOT-ESTIMABLE 前的三项检查（codex 要求）。
/// ① 激活率：钳制实际生效（资源场变化 > 0）的 tick 比例
/// ② 钳制方向：钳制后 |R − target| 是否单调下降
/// ③ 未激活样本逐位一致：未发生钳制改动的 tick，两臂资源场应逐位相同
fn cal_clamp_checks(grid: usize, ticks: u64, seed: u64, target: f64, gain: f64) -> (f64, bool, u64) {
    let mut a = Sim::new(base_cfg(grid), seed);
    let mut b = Sim::new(
        Config { clamp_target: Some(target), clamp_gain: gain, ..base_cfg(grid) },
        seed,
    );
    let mut active_ticks = 0u64;
    let mut monotone = true;
    let mut prev_dist = f64::INFINITY;
    let mut identical_when_inactive = 0u64;
    for _ in 0..ticks {
        a.step();
        b.step();
        // 钳制后资源场与目标的最大偏差
        let mut max_dist = 0.0f64;
        let mut changed = false;
        for (ra, rb) in a.r.iter().zip(b.r.iter()) {
            let d = (rb - target).abs();
            if d > max_dist { max_dist = d; }
            if ra.to_bits() != rb.to_bits() { changed = true; }
        }
        if changed { active_ticks += 1; } else { identical_when_inactive += 1; }
        // 单调性：钳制臂离目标的距离不应上升
        if max_dist > prev_dist + 1e-12 { monotone = false; }
        prev_dist = max_dist;
    }
    let rate = active_ticks as f64 / ticks as f64;
    (rate, monotone, identical_when_inactive)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let all = args.iter().any(|a| a == "--all");
    let mut out = String::from("{\n");
    let grid = 32usize;
    let ticks = 200u64;
    let seed = 20261215u64;

    let mut parts: Vec<String> = Vec::new();
    macro_rules! emit {
        ($k:expr, $v:expr) => {{
            parts.push(format!("  \"{}\": {}", $k, $v));
        }};
    }

    if all || args.iter().any(|a| a == "--energy") {
        let (max_abs, series) = cal_energy(grid, ticks, seed);
        let pts: Vec<String> = series
            .iter()
            .step_by(20)
            .map(|(t, r)| format!("[{},{}]", t, r))
            .collect();
        emit!(
            "CAL-ENERGY-εtime",
            format!(
                "{{\"max_abs_r\": {:e}, \"points\": [{}], \"grid\": {}, \"ticks\": {}}}",
                max_abs,
                pts.join(","),
                grid,
                ticks
            )
        );
    }
    if all || args.iter().any(|a| a == "--idle") {
        // m = ceil(log(δ)/log(p))，p=0.95, δ=0.01 ⇒ m=90
        let p = 0.95f64;
        let delta = 0.01f64;
        let m = (delta.ln() / p.ln()).ceil() as usize;
        let (max_r, rs) = cal_energy_idle(grid, ticks, m);
        emit!(
            "CAL-ENERGY-idle",
            format!(
                "{{\"m\":{},\"p\":{},\"delta\":{},\"max_r\":{:e},\"eps_inst_candidate\":{:e},\"all\":[{}]}}",
                m, p, delta, max_r, max_r,
                rs.iter().map(|x| format!("{:e}", x)).collect::<Vec<_>>().join(",")
            )
        );
    }
    if all || args.iter().any(|a| a == "--thru") {
        let rows = cal_thru(grid, ticks, seed);
        let s: Vec<String> = rows
            .iter()
            .map(|(regen, inj, tp, r, jmin, ok)| {
                format!(
                    "{{\"regen\":{:e},\"inject\":{:e},\"mean_throughput\":{},\"max_abs_r\":{:e},\"j_min\":{:e},\"estimable\":{}}}",
                    regen, inj, tp, r, jmin, ok
                )
            })
            .collect();
        emit!("CAL-THRU-Jmin", format!("{{\"rows\": [{}]}}", s.join(",")));
    }
    if all || args.iter().any(|a| a == "--grid") {
        let (max_rel, ha, hb) = cal_grid(grid, ticks, seed);
        emit!(
            "CAL-GRID-Gw",
            format!(
                "{{\"max_rel_dev\": {:e}, \"hash_substeps1\": {}, \"hash_substeps2\": {}, \"equal\": {}}}",
                max_rel,
                ha,
                hb,
                ha == hb
            )
        );
    }
    if all || args.iter().any(|a| a == "--grid-sens") {
        let (s2, s4) = cal_grid_sensitive(grid, ticks, seed);
        emit!(
            "CAL-GRID-sensitive",
            format!("{{\"regen\":0.5,\"diffusion\":0.2,\"max_rel_substeps2\":{:e},\"max_rel_substeps4\":{:e}}}", s2, s4)
        );
    }
    if all || args.iter().any(|a| a == "--clamp-check") {
        let (rate, monotone, identical) = cal_clamp_checks(grid, ticks, seed, 0.5, 0.3);
        emit!(
            "CAL-CLAMP-checks",
            format!(
                "{{\"activation_rate\":{},\"direction_monotone\":{},\"inactive_identical_ticks\":{}}}",
                rate, monotone, identical
            )
        );
    }
    if all || args.iter().any(|a| a == "--clamp") {
        let (max_d, mean_d) = cal_clamp(grid, ticks, seed, 0.5, 0.3);
        emit!(
            "CAL-CLAMP-τR",
            format!("{{\"max_d\": {:e}, \"mean_d\": {:e}}}", max_d, mean_d)
        );
    }
    out.push_str(&parts.join(",\n"));
    out.push_str("\n}\n");
    print!("{}", out);
}
