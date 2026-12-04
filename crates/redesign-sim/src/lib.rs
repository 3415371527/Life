//! redesign-sim —— 重设计 C1–C6 的**最小可标定模拟器**（2026-12-04）。
//!
//! 目标不是「做出生命」，而是**为仪器标定提供一个能跑、能守恒、能逐位复现的世界**：
//! - `CAL-THRU-Jmin` / `CAL-ENERGY-εtime` / `CAL-ENERGY-AGG` / `CAL-GRID-Gw` / `CAL-CLAMP-τR`
//!
//! 规格来源：`docs/redesign/25-SIM-SPEC-主路.md`（主路稿）。
//! **本 crate 是仪器，不是机制**：它只实现「能量守恒 + 固定 tick + 确定性」，不实现脑/记忆/进化。
//!
//! # 三条硬约束
//! 1. 逐位可复现：同一 `(seed, config)` ⇒ 轨迹哈希逐位相同。
//! 2. 零外部依赖（仅 std）。
//! 3. C1 世界更新不读任何个体目标。

pub mod brain;
pub mod coupled;
pub mod rng;
pub mod world;

pub use rng::SplitMix64;
pub use world::{Config, Sim, TickRecord};
pub use brain::{Brain, Sense, Trace};
pub use coupled::{Ablation, Agent, CoupledSim};
