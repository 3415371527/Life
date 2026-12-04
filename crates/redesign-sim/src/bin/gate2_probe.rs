//! 闸二探针：体→脑 / 脑→体 两条通路各消融，看「性质」是否消失。
//!
//! 用法：cargo run --offline -p redesign-sim --bin gate2_probe
//!
//! 输出 JSON：每臂的存活数、总储能、轨迹哈希、脑成本。
//! **这不是判定**——判定需要预注册效应量 + 统计门；本探针只给「消融是否改变轨迹」的原始证据。

use redesign_sim::coupled::CoupledSim;
use redesign_sim::Ablation;
use redesign_sim::Config;

fn cfg() -> Config {
    Config {
        grid: 16,
        regen: 0.05,
        cap: 2.0,
        diffusion: 0.1,
        inject_per_tick: 0.2,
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

fn run(ablation: Ablation, ticks: u64, seed: u64) -> (usize, f64, u64, f64) {
    let mut s = CoupledSim::new(cfg(), seed, [7u8; 32]);
    s.ablation = ablation;
    for _ in 0..ticks {
        s.step();
    }
    let e: f64 = s.e_store();
    let cost: f64 = s.agents.iter().map(|a| a.brain_cost_total).sum();
    let _resid = s.residual();
    // coupled 不走 world.step ⇒ world.trace_hash 恒为初值；用 coupled 自己的账本哈希
    let h: u64 = s.ledger.iter().flat_map(|r| [r.e_store.to_bits(), r.e_in.to_bits(), r.e_out.to_bits()]).fold(0xcbf29ce484222325u64, |a, b| (a ^ b).wrapping_mul(0x100000001b3));
    (s.alive(), e, h, cost)
}

fn main() {
    let ticks = 300u64;
    let seed = 20261220u64;
    let full = run(Ablation::default(), ticks, seed);
    let no_sense = run(Ablation { sense_to_brain: true, ..Default::default() }, ticks, seed);
    let no_motor = run(Ablation { brain_to_body: true, ..Default::default() }, ticks, seed);
    println!("{{");
    println!("  \"ticks\": {},", ticks);
    println!("  \"full\": {{\"alive\": {}, \"e\": {}, \"hash\": {}, \"brain_cost\": {}}},", full.0, full.1, full.2, full.3);
    println!("  \"no_sense_to_brain\": {{\"alive\": {}, \"e\": {}, \"hash\": {}, \"brain_cost\": {}}},", no_sense.0, no_sense.1, no_sense.2, no_sense.3);
    println!("  \"no_brain_to_body\": {{\"alive\": {}, \"e\": {}, \"hash\": {}, \"brain_cost\": {}}},", no_motor.0, no_motor.1, no_motor.2, no_motor.3);
    println!("  \"sense_ablation_changes_trace\": {},", full.2 != no_sense.2);
    println!("  \"motor_ablation_changes_trace\": {}", full.2 != no_motor.2);
    println!("}}");
}
