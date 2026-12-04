//! 耦合世界：C1 + C2 + C3 + C4 + C6（2026-12-04，v2）。
//!
//! 规格：`26-SIM-SPEC-合并稿.md` §1.5/§5/§1.6/§1.7。
//! 审计：`29-IMPL-AUDIT-合并稿.md`（两路判 BROKEN，本版修 P0-1/P0-2/P1-4）。
//!
//! # v2 修了什么（对应审计条目）
//! - **P0-1 单一状态源**：删掉 `world.spawn` 造出的僵尸体；`agents` 是**唯一**的个体状态。
//!   守恒账改为 `coupled_e_store()` = 资源场 + agents，`coupled_residual()` 逐 tick 可断言。
//! - **P0-2 延迟分层**：运动 1 / 分配 5 / 生长 20 tick，**分别入队**，不再统一 1 tick。
//! - **P1-4 RNG**：`rng_for(agent_id, purpose)` = `H(root_seed, agent_id, purpose)`，
//!   不依赖 Vec 下标或共享流；agent 增删不改变既有 agent 的轨迹。
//!
//! # 仍未修（backlog，见 `29` §3）
//! - 消融 surrogate 的分布匹配（P0-3）：当前仍是「参考均值 + 高斯噪声」，已知不满足
//!   通道相关/时间自相关匹配。**闸二不得据此判 PASS。**
//! - `goal` 的 sin 投影是手植结构（P2-6），只能作受控仪器。

use crate::brain::{Brain, Sense, A_DIM, S_DIM};
use crate::rng::SplitMix64;
use crate::world::{Config, Sim, KAPPA};

/// 三条通路的延迟（tick），来自 `04-merge.md` §2（冻结）。
pub const DELAY_MOVE: u64 = 1;
pub const DELAY_ALLOC: u64 = 5;
pub const DELAY_GROW: u64 = 20;

/// 消融开关。
#[derive(Clone, Copy, Debug, Default)]
pub struct Ablation {
    /// 体→脑：用分布匹配（**已知不足**，见 backlog）的轨迹替换真实体感。
    pub sense_to_brain: bool,
    /// 脑→体：用零信号替换脑输出（**已知不等价于同均值同方差**，见 backlog）。
    pub brain_to_body: bool,
}

/// 一个带脑的个体。
#[derive(Clone, Debug)]
pub struct Agent {
    pub id: u64,
    pub lineage: u64,
    pub x: usize,
    pub y: usize,
    pub e_store: f64,
    pub m_struct: f64,
    pub damage: f64,
    pub alive: bool,
    pub death_tick: Option<u64>,
    pub brain: Brain,
    /// 延迟队列：(到达 tick, 动作)。
    pub pending: Vec<(u64, [f64; A_DIM])>,
    pub brain_cost_total: f64,
}

/// 耦合模拟器。**agents 是唯一状态源**；`world.bodies` 保持为空。
pub struct CoupledSim {
    pub world: Sim,
    pub agents: Vec<Agent>,
    pub ablation: Ablation,
    /// 根种子（计数器式 RNG 的根）。
    root_seed: u64,
    /// 体→脑替代轨迹的参考统计（已知不足）。
    ref_mean: [f64; S_DIM],
    frozen: bool,
    /// 逐 tick 账本（coupled 自己记，含 agents）。
    pub ledger: Vec<LedgerRecord>,
    /// 累计注入 / 废热（coupled 口径）。
    pub e_in_total: f64,
    pub e_out_total: f64,
    /// 初始储能基准。
    pub e_store_0: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct LedgerRecord {
    pub t: u64,
    pub e_in: f64,
    pub e_out: f64,
    pub e_store: f64,
    pub alive: usize,
}

/// 计数器式 RNG：`H(root, agent_id, purpose)`，**不依赖遍历顺序**。
fn rng_for(root: u64, agent_id: u64, purpose: u64) -> SplitMix64 {
    let mut x = root ^ 0xA076_1D64_78BD_642F;
    x = x.wrapping_mul(0xE703_7ED1_A0B4_28DB).wrapping_add(agent_id);
    x ^= x >> 32;
    x = x.wrapping_mul(0x8EBC_6AF0_9C88_C6E3).wrapping_add(purpose);
    SplitMix64::new(x ^ (x >> 29))
}

impl CoupledSim {
    pub fn new(cfg: Config, world_seed: u64, genome: [u8; 32]) -> Self {
        // 单一状态源：world.bodies 保持为空（不再 spawn 僵尸体）
        let world = Sim::new(cfg, world_seed);
        let g = world.cfg.grid;
        let brain = Brain::from_genome(&genome);
        let agent = Agent {
            id: 0,
            lineage: 0,
            x: g / 2,
            y: g / 2,
            e_store: 1.0,
            m_struct: 1.0,
            damage: 0.0,
            alive: true,
            death_tick: None,
            brain,
            pending: Vec::new(),
            brain_cost_total: 0.0,
        };
        let e_store_0 = world.r.iter().sum::<f64>() + agent.e_store + agent.m_struct * KAPPA;
        CoupledSim {
            world,
            agents: vec![agent],
            ablation: Ablation::default(),
            root_seed: world_seed,
            ref_mean: [0.0; S_DIM],
            frozen: false,
            ledger: Vec::new(),
            e_in_total: 0.0,
            e_out_total: 0.0,
            e_store_0,
        }
    }

    /// 全系统储能（**唯一口径**）：资源场 + agents。
    pub fn e_store(&self) -> f64 {
        self.world.r.iter().sum::<f64>()
            + self
                .agents
                .iter()
                .filter(|a| a.alive)
                .map(|a| a.e_store + a.m_struct * KAPPA)
                .sum::<f64>()
    }

    /// 守恒残差（逐 tick 可断言）。
    pub fn residual(&self) -> f64 {
        self.e_in_total - self.e_out_total - (self.e_store() - self.e_store_0)
    }

    fn sense_of(&self, i: usize) -> Sense {
        let a = &self.agents[i];
        let j = self.world.idx(a.x, a.y);
        Sense {
            e_dev: (a.e_store - 1.0).clamp(-1.0, 1.0),
            damage: a.damage.clamp(0.0, 1.0),
            m_load: (a.m_struct / 2.0).clamp(0.0, 1.0),
            local_r: (self.world.r[j] / self.world.cfg.cap).clamp(0.0, 1.0),
            pred_err: a.brain.pred_err.clamp(0.0, 1.0),
        }
    }

    fn replacement_sense(&self, agent_id: u64, tick: u64) -> Sense {
        // 已知不足：只用参考均值 + 高斯噪声，不匹配通道相关/ACF（见 backlog）
        let mut rng = rng_for(self.root_seed, agent_id, 1000 + tick);
        let mut v = [0.0f64; S_DIM];
        for k in 0..S_DIM {
            v[k] = self.ref_mean[k] + 0.3 * rng.next_normal();
        }
        Sense {
            e_dev: v[0].clamp(-1.0, 1.0),
            damage: v[1].clamp(0.0, 1.0),
            m_load: v[2].clamp(0.0, 1.0),
            local_r: v[3].clamp(0.0, 1.0),
            pred_err: v[4].clamp(0.0, 1.0),
        }
    }

    pub fn step(&mut self) {
        let t = self.world.t;
        let mut e_in = 0.0;
        let mut e_out = 0.0;

        // ---- 1. 资源场（C1） ----
        e_in += self.advance_field();

        // ---- 2. 体→脑（采样在来源 tick，入延迟队列由 Brain 内部处理） ----
        for i in 0..self.agents.len() {
            if !self.agents[i].alive {
                continue;
            }
            let aid = self.agents[i].id;
            let s = if self.ablation.sense_to_brain {
                self.replacement_sense(aid, t)
            } else {
                self.sense_of(i)
            };
            self.agents[i].brain.sense(s);
        }

        // ---- 3. 脑前向 + 成本 + 按通道延迟入队（P0-2） ----
        for i in 0..self.agents.len() {
            if !self.agents[i].alive {
                continue;
            }
            let (a, cost) = self.agents[i].brain.forward(1e-4, 1e-3);
            if self.agents[i].e_store < cost {
                e_out += self.kill(i);
                continue;
            }
            self.agents[i].e_store -= cost;
            self.agents[i].brain_cost_total += cost;
            e_out += cost; // 脑热

            let act = if self.ablation.brain_to_body {
                [0.0f64; A_DIM]
            } else {
                a
            };
            // 三条通路分别入队，延迟不同（P0-2）
            let mut move_act = [0.0f64; A_DIM];
            move_act[0..4].copy_from_slice(&act[0..4]);
            let mut alloc_act = [0.0f64; A_DIM];
            alloc_act[4] = act[4];
            let mut grow_act = [0.0f64; A_DIM];
            grow_act[5] = act[5];
            self.agents[i].pending.push((t + DELAY_MOVE, move_act));
            self.agents[i].pending.push((t + DELAY_ALLOC, alloc_act));
            self.agents[i].pending.push((t + DELAY_GROW, grow_act));
        }

        // ---- 4. 结算到期动作（按到达 tick 精确） ----
        for i in 0..self.agents.len() {
            if !self.agents[i].alive {
                continue;
            }
            let mut due = Vec::new();
            self.agents[i].pending.retain(|(at, a)| {
                if *at <= t {
                    due.push(*a);
                    false
                } else {
                    true
                }
            });
            for act in due {
                e_out += self.apply_action(i, act);
            }
        }

        // ---- 5. 代谢（维持 + 摄食） ----
        for i in 0..self.agents.len() {
            if !self.agents[i].alive {
                continue;
            }
            let maint = 0.002 * self.agents[i].m_struct;
            if self.agents[i].e_store < maint {
                e_out += self.kill(i);
                continue;
            }
            self.agents[i].e_store -= maint;
            e_out += maint;
            let j = self.world.idx(self.agents[i].x, self.agents[i].y);
            let take = 0.1f64.min(self.world.r[j]).max(0.0);
            self.world.r[j] -= take;
            self.agents[i].e_store += take;
            let cap = self.agents[i].m_struct * KAPPA;
            if self.agents[i].e_store > cap {
                e_out += self.agents[i].e_store - cap;
                self.agents[i].e_store = cap;
            }
            if self.agents[i].m_struct < 0.05 || self.agents[i].damage >= 1.0 {
                e_out += self.kill(i);
            }
        }

        // ---- 6. 冻结替代统计（前 50 tick） ----
        if !self.frozen && t >= 50 {
            self.freeze_stats();
        }

        // ---- 7. 账本（唯一口径） ----
        self.e_in_total += e_in;
        self.e_out_total += e_out;
        self.ledger.push(LedgerRecord {
            t,
            e_in,
            e_out,
            e_store: self.e_store(),
            alive: self.alive(),
        });
        self.world.t += 1;
    }

    /// 推进资源场，返回注入量。
    fn advance_field(&mut self) -> f64 {
        let n = self.world.cfg.grid * self.world.cfg.grid;
        let nsub = self.world.cfg.substeps.max(1) as f64;
        let dt = 1.0 / nsub;
        let rho = self.world.cfg.regen.clamp(0.0, 0.999_999);
        let k_r = if rho > 0.0 { -(1.0 - rho).ln() } else { 0.0 };
        let rho_n = if k_r > 0.0 { 1.0 - (-k_r * dt).exp() } else { 0.0 };
        let mut e_in = 0.0;
        for _ in 0..self.world.cfg.substeps {
            if self.world.cfg.inject_per_tick > 0.0 {
                let per = self.world.cfg.inject_per_tick * dt / n as f64;
                for v in self.world.r.iter_mut() {
                    *v += per;
                }
                e_in += self.world.cfg.inject_per_tick * dt;
            }
            for v in self.world.r.iter_mut() {
                let d = rho_n * (self.world.cfg.cap - *v);
                *v += d;
                e_in += d;
            }
            let share = self.world.cfg.diffusion * dt * 0.25;
            if share > 0.0 {
                let keep = 1.0 - 4.0 * share;
                let old = self.world.r.clone();
                let g = self.world.cfg.grid;
                for y in 0..g {
                    for x in 0..g {
                        let i = y * g + x;
                        let nb = old[self.world.idx(x + 1, y)]
                            + old[self.world.idx(x.wrapping_sub(1), y)]
                            + old[self.world.idx(x, y + 1)]
                            + old[self.world.idx(x, y.wrapping_sub(1))];
                        self.world.r[i] = keep * old[i] + share * nb;
                    }
                }
            }
        }
        e_in
    }

    fn kill(&mut self, i: usize) -> f64 {
        let a = &mut self.agents[i];
        if !a.alive {
            return 0.0;
        }
        let e = a.e_store + a.m_struct * KAPPA;
        a.e_store = 0.0;
        a.m_struct = 0.0;
        a.alive = false;
        a.death_tick = Some(self.world.t);
        e
    }

    /// 返回本动作产生的废热（用于账本）。
    fn apply_action(&mut self, i: usize, a: [f64; A_DIM]) -> f64 {
        let mut out = 0.0;
        let g = self.world.cfg.grid;
        let dx = (a[0] - a[1]) * 2.0;
        let dy = (a[2] - a[3]) * 2.0;
        let nx = ((self.agents[i].x as f64 + dx).round() as isize).rem_euclid(g as isize) as usize;
        let ny = ((self.agents[i].y as f64 + dy).round() as isize).rem_euclid(g as isize) as usize;
        let move_cost = 0.001 * (dx * dx + dy * dy);
        if self.agents[i].e_store >= move_cost {
            self.agents[i].e_store -= move_cost;
            out += move_cost;
            self.agents[i].x = nx;
            self.agents[i].y = ny;
        }
        let repair = a[4].max(0.0) * 0.01;
        if self.agents[i].e_store >= repair {
            self.agents[i].e_store -= repair;
            self.agents[i].damage = (self.agents[i].damage - repair).max(0.0);
            out += repair;
        }
        let grow = a[5].max(0.0) * 0.01;
        if self.agents[i].e_store >= grow {
            self.agents[i].e_store -= grow;
            self.agents[i].m_struct += grow;
        }
        out
    }

    fn freeze_stats(&mut self) {
        let s = self.sense_of(0);
        self.ref_mean = s.to_vec();
        self.frozen = true;
    }

    pub fn alive(&self) -> usize {
        self.agents.iter().filter(|a| a.alive).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> Config {
        Config {
            grid: 8,
            regen: 0.05,
            cap: 2.0,
            diffusion: 0.1,
            inject_per_tick: 0.5,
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

    #[test]
    fn conservation_every_tick() {
        // 审计 ① 的修复验证：逐 tick 断言守恒
        let mut s = CoupledSim::new(cfg(), 42, [9u8; 32]);
        for _ in 0..200 {
            s.step();
            let r = s.residual();
            let scale = 1.0 + s.e_in_total.abs().max(s.e_out_total.abs());
            assert!(r.abs() <= 1e-9 * scale, "t={} residual={r:e}", s.world.t);
        }
    }

    #[test]
    fn deterministic() {
        let run = || {
            let mut s = CoupledSim::new(cfg(), 42, [9u8; 32]);
            for _ in 0..100 {
                s.step();
            }
            s.ledger.iter().map(|r| r.e_store.to_bits()).fold(0u64, |a, b| a ^ b)
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn delays_are_distinct() {
        // 审计 ④ 的修复验证：三条通路延迟不同
        let mut s = CoupledSim::new(cfg(), 1, [1u8; 32]);
        s.step();
        let arrivals: Vec<u64> = s.agents[0].pending.iter().map(|(at, _)| *at).collect();
        assert!(arrivals.contains(&1), "move delay 1 missing: {arrivals:?}");
        assert!(arrivals.contains(&5), "alloc delay 5 missing: {arrivals:?}");
        assert!(arrivals.contains(&20), "grow delay 20 missing: {arrivals:?}");
    }

    #[test]
    fn brain_costs_energy() {
        let mut s = CoupledSim::new(cfg(), 1, [1u8; 32]);
        for _ in 0..20 {
            s.step();
        }
        assert!(s.agents[0].brain_cost_total > 0.0);
    }

    #[test]
    fn ablation_changes_trajectory() {
        let mut a = CoupledSim::new(cfg(), 7, [3u8; 32]);
        let mut b = CoupledSim::new(cfg(), 7, [3u8; 32]);
        b.ablation.sense_to_brain = true;
        for _ in 0..80 {
            a.step();
            b.step();
        }
        let ha: u64 = a.ledger.iter().map(|r| r.e_store.to_bits()).fold(0u64, |x, y| x ^ y);
        let hb: u64 = b.ledger.iter().map(|r| r.e_store.to_bits()).fold(0u64, |x, y| x ^ y);
        assert_ne!(ha, hb, "sense ablation had no effect");
    }

    #[test]
    fn brain_to_body_ablation_changes_trajectory() {
        let mut a = CoupledSim::new(cfg(), 8, [4u8; 32]);
        let mut b = CoupledSim::new(cfg(), 8, [4u8; 32]);
        b.ablation.brain_to_body = true;
        for _ in 0..80 {
            a.step();
            b.step();
        }
        let ha: u64 = a.ledger.iter().map(|r| r.e_store.to_bits()).fold(0u64, |x, y| x ^ y);
        let hb: u64 = b.ledger.iter().map(|r| r.e_store.to_bits()).fold(0u64, |x, y| x ^ y);
        assert_ne!(ha, hb, "motor ablation had no effect");
    }

    #[test]
    fn rng_independent_of_agent_order() {
        // 审计 ⑥：不同 agent_id 的 RNG 互不影响
        let a1 = rng_for(42, 1, 7).next_u64();
        let a2 = rng_for(42, 2, 7).next_u64();
        assert_ne!(a1, a2);
        // 同一 (root, id, purpose) 稳定
        assert_eq!(rng_for(42, 1, 7).next_u64(), rng_for(42, 1, 7).next_u64());
        // 不同 purpose 不同
        assert_ne!(rng_for(42, 1, 7).next_u64(), rng_for(42, 1, 8).next_u64());
    }
}
