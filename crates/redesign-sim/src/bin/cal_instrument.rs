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
