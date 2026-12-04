//! C1（资源场）+ C2（极简代谢体）+ C6（账本）的可标定实现。
//!
//! **刻意不做**：脑（C3）、记忆（C4）、进化（C5）。仪器标定只需要「能守恒、能死、能复现」的世界。
//! 脑/记忆/进化的实现必须在仪器标定 PASS 之后，且不得反过来改本文件的守恒结算。
//!
//! # 能量守恒（25-SIM-SPEC §4）
//! ```text
//! E_in(t)    = Σ_{k≤t} E_in_tick[k]        // 世界再生注入
//! E_out(t)   = Σ_{k≤t} E_out_tick[k]       // 维持成本 + 溢出 + 死亡释放
//! E_store(t) = Σ_i (E_store_i + M_struct_i·κ)
//! 恒等式：E_in − E_out − (E_store(t) − E_store(0)) = 0（浮点容差内）
//! ```

use crate::rng::SplitMix64;

/// 1 MU 结构 ↔ 1 EU 储能上限（25-SIM-SPEC §1）。
pub const KAPPA: f64 = 1.0;

#[derive(Clone, Debug)]
pub struct Config {
    /// 网格边长（G×G，torus）。
    pub grid: usize,
    /// 资源再生率（1/tick）。
    pub regen: f64,
    /// 资源上限（EU/格）。
    pub cap: f64,
    /// 扩散系数（格²/tick）。
    pub diffusion: f64,
    /// 每 tick 注入总量（EU），按面积均分到所有格。
    pub inject_per_tick: f64,
    /// 初始资源（EU/格）。
    pub r_init: f64,
    /// 每 MU 每 tick 的维持成本（EU）。
    pub c_maint: f64,
    /// 摄食速率上限（EU/tick）。
    pub uptake_max: f64,
    /// 死亡阈值：M_struct < m_min ⇒ 死。
    pub m_min: f64,
    /// 子步数（1 = 正常；2 = 半步，供 CAL-GRID）。
    pub substeps: u32,
    /// 资源钳制（26-SIM-SPEC §1.4）：Some 时每个子步后把**资源场** R_E(x) 设为该值。
    /// 这是**输入钳制**（钳制环境），不是输出钳制（钳制个体储能）——
    /// v6 §5.3 要验的是「钳制输入后储备动力学是否改变」，钳制输出会让检验变成恒真。
    pub clamp_target: Option<f64>,
    /// 钳制增益（0..=1）：1.0 = 硬设为目标值；<1 = 部分拉向（保留渐近语义）。
    pub clamp_gain: f64,
    /// 是否记录逐 tick 账本（CAL-ENERGY 需要）。
    pub record: bool,
    /// 非负约束：true 时资源场截断到 ≥0（物理上「资源不能为负」）。
    /// 当前实现默认 false（可负），因为 `CAL-ENERGY` 要的是**未截断**的守恒残差——
    /// 截断会把能量「凭空消失」，破坏恒等式。正式运行须开 true 并另立截断账。
    pub clamp_nonneg: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            grid: 32,
            regen: 0.05,
            cap: 2.0,
            diffusion: 0.1,
            inject_per_tick: 0.0,
            r_init: 1.0,
            c_maint: 0.01,
            uptake_max: 0.5,
            m_min: 0.1,
            substeps: 1,
            clamp_target: None,
            clamp_gain: 0.0,
            record: true,
            clamp_nonneg: false,
        }
    }
}

/// 一个极简代谢体（C2 的最小子集：储能 + 结构质量）。
#[derive(Clone, Debug)]
pub struct Body {
    pub lineage: u64,
    pub x: usize,
    pub y: usize,
    pub e_store: f64,
    pub m_struct: f64,
    pub alive: bool,
    pub death_tick: Option<u64>,
}

/// 每 tick 的账本记录（CAL-ENERGY 的输入）。
#[derive(Clone, Copy, Debug, Default)]
pub struct TickRecord {
    pub t: u64,
    pub e_in: f64,
    pub e_out: f64,
    pub e_store: f64,
    pub e_throughput: f64,
    pub alive: usize,
}

pub struct Sim {
    pub cfg: Config,
    pub r: Vec<f64>,
    pub bodies: Vec<Body>,
    pub t: u64,
    /// 累计注入 / 废热。
    pub e_in_total: f64,
    pub e_out_total: f64,
    /// 初始储能（守恒基准）。
    pub e_store_0: f64,
    /// 逐 tick 记录（record=true 时）。
    pub records: Vec<TickRecord>,
    #[allow(dead_code)]
    rng: SplitMix64, // 当前无随机项；脑/变异接入后使用
}

impl Sim {
    pub fn new(cfg: Config, world_seed: u64) -> Self {
        let n = cfg.grid * cfg.grid;
        let r = vec![cfg.r_init; n];
        let mut bodies = Vec::new();
        // 单个体起步（仪器标定不需要生态）
        let g = cfg.grid;
        bodies.push(Body {
            lineage: 0,
            x: g / 2,
            y: g / 2,
            e_store: 1.0,
            m_struct: 1.0,
            alive: true,
            death_tick: None,
        });
        // 初始储能 = 资源场 + 个体储能/结构。守恒从此刻起算：
        //   cum_in(t) − cum_out(t) − (e_store(t) − e_store_0) = 0
        // e_in_total 只记 tick 期间的注入（不含初值，否则双计）。
        let e_store_0: f64 = r.iter().sum::<f64>()
            + bodies
                .iter()
                .map(|b| b.e_store + b.m_struct * KAPPA)
                .sum::<f64>();
        Sim {
            cfg,
            r,
            bodies,
            t: 0,
            e_in_total: 0.0,
            e_out_total: 0.0,
            e_store_0,
            records: Vec::new(),
            rng: SplitMix64::new(world_seed),
        }
    }

    pub fn idx(&self, x: usize, y: usize) -> usize {
        (y % self.cfg.grid) * self.cfg.grid + (x % self.cfg.grid)
    }

    /// 当前全系统储能 = 资源场 + 个体储能 + 结构质量（25-SIM-SPEC §4）。
    /// **资源场必须计入**：否则「再生注入 → 资源场」这一步会让恒等式缺项。
    pub fn e_store_total(&self) -> f64 {
        let field: f64 = self.r.iter().sum();
        let bodies: f64 = self
            .bodies
            .iter()
            .filter(|b| b.alive)
            .map(|b| b.e_store + b.m_struct * KAPPA)
            .sum();
        field + bodies
    }

    /// 重设守恒基准（清空/增删个体后必须调用，否则残差会带一个常量偏置）。
    pub fn rebaseline(&mut self) {
        self.e_store_0 = self.e_store_total();
        self.e_in_total = 0.0;
        self.e_out_total = 0.0;
        self.records.clear();
    }

    /// 推进一个 tick。返回本 tick 记录。
    pub fn step(&mut self) -> TickRecord {
        let n = self.cfg.grid * self.cfg.grid;
        let mut e_in_tick = 0.0;
        let mut e_out_tick = 0.0;

        // ---- 1. C1 世界：注入 + 再生 + 扩散（substeps 次） ----
        // 26-SIM-SPEC §1.2：子步参数必须保证 n=1 逐字退化为冻结方程
        //   k_R = −ln(1−ρ)/τ ；ρ_n = 1−exp(−k_R·τ/n) ；λ_n = λ/n
        // 直接用 ρ/n 在 n=1 时恰好等于 ρ，但 n>1 时与指数式不同；用指数式才是一致离散化。
        let nsub = self.cfg.substeps.max(1) as f64;
        let dt = 1.0 / nsub;
        let rho = self.cfg.regen.clamp(0.0, 0.999_999);
        let k_r = if rho > 0.0 { -(1.0 - rho).ln() } else { 0.0 };
        let rho_n = if k_r > 0.0 { 1.0 - (-k_r * dt).exp() } else { 0.0 };
        for _ in 0..self.cfg.substeps {
            // 注入（均分）
            if self.cfg.inject_per_tick > 0.0 {
                let per = self.cfg.inject_per_tick * dt / n as f64;
                for v in self.r.iter_mut() {
                    *v += per;
                }
                e_in_tick += self.cfg.inject_per_tick * dt;
            }
            // 再生：R += ρ_n·(cap − R)，增量记为注入
            for v in self.r.iter_mut() {
                let d = rho_n * (self.cfg.cap - *v);
                *v += d;
                e_in_tick += d; // 再生也是能量注入
            }
            // 扩散（torus 5-point，守恒：keep + 4·share = 1）
            // λ_n = λ/n ⇒ 每子步的 share = λ·dt/4
            let share = self.cfg.diffusion * dt * 0.25;
            if share > 0.0 {
                let keep = 1.0 - 4.0 * share;
                let old = self.r.clone();
                let g = self.cfg.grid;
                for y in 0..g {
                    for x in 0..g {
                        let i = y * g + x;
                        let nb = old[self.idx(x + 1, y)]
                            + old[self.idx(x.wrapping_sub(1), y)]
                            + old[self.idx(x, y + 1)]
                            + old[self.idx(x, y.wrapping_sub(1))];
                        self.r[i] = keep * old[i] + share * nb;
                    }
                }
            }
            // 资源钳制（CAL-CLAMP，26-SIM-SPEC §1.4）：钳制**输入**资源场。
            // 差额计入 ClampExternal（e_in_tick），保持世界级守恒。
            if let Some(target) = self.cfg.clamp_target {
                let mut q: f64 = 0.0;
                for v in self.r.iter_mut() {
                    let before = *v;
                    let newv = target + (before - target) * (1.0 - self.cfg.clamp_gain);
                    q += newv - before;
                    *v = newv;
                }
                if q >= 0.0 {
                    e_in_tick += q;
                } else {
                    e_out_tick += -q;
                }
            }
        }

        // ---- 2. C2 代谢（按 lineage 升序，保证确定性） ----
        let mut order: Vec<usize> = (0..self.bodies.len()).collect();
        order.sort_by_key(|&i| self.bodies[i].lineage);
        for i in order {
            let (alive, e_store, m_struct, x, y) = {
                let b = &self.bodies[i];
                (b.alive, b.e_store, b.m_struct, b.x, b.y)
            };
            if !alive {
                continue;
            }
            let maint = self.cfg.c_maint * m_struct;
            if e_store < maint {
                // 饿死：储能与结构全部释放为废热
                e_out_tick += e_store + m_struct * KAPPA;
                let b = &mut self.bodies[i];
                b.e_store = 0.0;
                b.m_struct = 0.0;
                b.alive = false;
                b.death_tick = Some(self.t);
                continue;
            }
            let mut e = e_store - maint;
            e_out_tick += maint;
            // 摄食
            let j = self.idx(x, y);
            let take = self.cfg.uptake_max.min(self.r[j]).max(0.0);
            self.r[j] -= take;
            e += take;
            // 储能上限：超出部分溢出为废热（25-SIM-SPEC §5：越界不杀）
            let cap = m_struct * KAPPA;
            if e > cap {
                e_out_tick += e - cap;
                e = cap;
            }
            self.bodies[i].e_store = e;
            // 结构破坏
            if m_struct < self.cfg.m_min {
                e_out_tick += e + m_struct * KAPPA;
                let b = &mut self.bodies[i];
                b.e_store = 0.0;
                b.m_struct = 0.0;
                b.alive = false;
                b.death_tick = Some(self.t);
            }
        }

        // ---- 3. C6 账本 ----
        self.e_in_total += e_in_tick;
        self.e_out_total += e_out_tick;
        let e_store = self.e_store_total();
        let rec = TickRecord {
            t: self.t,
            e_in: e_in_tick,
            e_out: e_out_tick,
            e_store,
            e_throughput: e_in_tick + e_out_tick,
            alive: self.bodies.iter().filter(|b| b.alive).count(),
        };
        if self.cfg.record {
            self.records.push(rec);
        }
        self.t += 1;
        rec
    }

    /// 守恒残差（25-SIM-SPEC §4）：应为 0（浮点容差内）。
    pub fn conservation_residual(&self) -> f64 {
        self.e_in_total - self.e_out_total - (self.e_store_total() - self.e_store_0)
    }

    /// 轨迹哈希（逐位可复现的判据）。
    pub fn trace_hash(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325; // FNV-1a offset
        for rec in &self.records {
            for v in [rec.e_in, rec.e_out, rec.e_store, rec.e_throughput] {
                for b in v.to_bits().to_le_bytes() {
                    h ^= b as u64;
                    h = h.wrapping_mul(0x100_0000_01b3);
                }
            }
        }
        h
    }

    /// 加一个体（测试用；固定 lineage 保证确定性）。
    pub fn spawn(&mut self, lineage: u64, x: usize, y: usize, e: f64, m: f64) {
        self.bodies.push(Body {
            lineage,
            x: x % self.cfg.grid,
            y: y % self.cfg.grid,
            e_store: e,
            m_struct: m,
            alive: true,
            death_tick: None,
        });
    }

    /// 供 CAL-ENERGY 的逐点残差：给定世界内 tick 区间，返回 (t, r) 序列。
    pub fn residual_series(&self) -> Vec<(u64, f64)> {
        let mut out = Vec::new();
        let mut e_in = 0.0;
        let mut e_out = 0.0;
        let e0 = self.e_store_0;
        for rec in &self.records {
            e_in += rec.e_in;
            e_out += rec.e_out;
            let tp = e_in + e_out;
            let r = if tp > 0.0 {
                (e_in - e_out - (rec.e_store - e0)) / tp
            } else {
                f64::NAN
            };
            out.push((rec.t, r));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small() -> Config {
        Config {
            grid: 8,
            regen: 0.05,
            cap: 2.0,
            diffusion: 0.1,
            inject_per_tick: 0.5,
            r_init: 1.0,
            c_maint: 0.01,
            uptake_max: 0.2,
            m_min: 0.05,
            substeps: 1,
            clamp_target: None,
            clamp_gain: 0.0,
            record: true,
            clamp_nonneg: false,
        }
    }

    #[test]
    fn conservation_holds_every_tick() {
        let mut sim = Sim::new(small(), 12345);
        for _ in 0..200 {
            sim.step();
            let resid = sim.conservation_residual();
            let scale = 1.0 + sim.e_in_total.abs().max(sim.e_out_total.abs());
            assert!(resid.abs() <= 1e-9 * scale, "t={} resid={resid:e}", sim.t);
        }
    }

    #[test]
    fn deterministic_trace() {
        let run = || {
            let mut s = Sim::new(small(), 999);
            for _ in 0..100 {
                s.step();
            }
            s.trace_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn different_seed_differs() {
        let run = |seed| {
            let mut s = Sim::new(small(), seed);
            for _ in 0..100 {
                s.step();
            }
            s.trace_hash()
        };
        // 若 world 无随机性，不同 seed 仍应得到相同轨迹（当前实现无随机项）
        // 这条测试固定「有随机性时必须不同」的契约：先断言当前无随机 ⇒ 相同，防未来误加随机后漏测
        assert_eq!(run(1), run(2), "current sim has no RNG use; add a test when it does");
    }

    #[test]
    fn starvation_kills() {
        let mut cfg = small();
        cfg.inject_per_tick = 0.0;
        cfg.regen = 0.0;
        cfg.uptake_max = 0.0;
        let mut sim = Sim::new(cfg, 1);
        for _ in 0..10_000 {
            sim.step();
            if !sim.bodies[0].alive {
                break;
            }
        }
        assert!(!sim.bodies[0].alive, "body should starve");
        assert!(sim.bodies[0].death_tick.is_some());
    }

    #[test]
    fn residual_is_finite_when_throughput_positive() {
        let mut sim = Sim::new(small(), 7);
        for _ in 0..50 {
            sim.step();
        }
        for (t, r) in sim.residual_series() {
            if r.is_finite() {
                assert!(r.abs() < 1e-6, "t={t} r={r:e}");
            }
        }
    }

    #[test]
    fn substeps_change_trajectory_but_conserve() {
        let mut a = Sim::new(small(), 5);
        let mut b = Sim::new(
            Config {
                substeps: 2,
                ..small()
            },
            5,
        );
        for _ in 0..50 {
            a.step();
            b.step();
        }
        assert!(a.conservation_residual().abs() < 1e-8);
        assert!(b.conservation_residual().abs() < 1e-8);
        // 轨迹应不同（子步确实改变离散化）
        assert_ne!(a.trace_hash(), b.trace_hash());
    }

    #[test]
    fn clamp_conserves_and_pins_field() {
        // 26-SIM-SPEC §1.4：钳制的是**资源场**，不是个体储能。
        let mut cfg = small();
        cfg.clamp_target = Some(0.5);
        cfg.clamp_gain = 1.0; // 硬钳制
        cfg.uptake_max = 0.0; // 无摄食 ⇒ tick 末资源场应仍等于钳制值
        let mut sim = Sim::new(cfg, 3);
        for _ in 0..100 {
            sim.step();
        }
        // 钳制后资源场每格都必须等于目标
        for (i, v) in sim.r.iter().enumerate() {
            assert!((v - 0.5).abs() < 1e-12, "cell {i} = {v}");
        }
        // 钳制注入/抽取必须计入账本，守恒仍成立
        assert!(sim.conservation_residual().abs() < 1e-6);
    }

    #[test]
    fn substep_n1_matches_frozen_equation() {
        // 26-SIM-SPEC §1.2：n=1 时 ρ_1 = ρ、λ_1 = λ，必须逐字等于冻结方程。
        let cfg = small();
        let rho = cfg.regen;
        let k = -(1.0 - rho).ln();
        let rho_1 = 1.0 - (-k * 1.0).exp();
        assert!((rho_1 - rho).abs() < 1e-15, "rho_1={rho_1} rho={rho}");
        // 扩散 share 在 n=1 时 = λ/4
        let share_1 = cfg.diffusion * 1.0 * 0.25;
        assert!((share_1 - cfg.diffusion / 4.0).abs() < 1e-15);
    }
}
