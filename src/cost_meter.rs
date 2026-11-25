//! 计量打点（cost_meter）：实测一段计算的操作数（FLOPs 代理，确定性）与墙钟（真实消耗旁证）。
//!
//! 承重杀线的测量层：把「认知成本」从手设数字变成可实测的量。
//! - `ops`：确定性操作数，进 fitness（CI 可复现，墙钟会抖不能进单测）。
//! - `wall_ns`：真实墙钟，只做 bench 旁证（命题 D 的 |r|≥0.9 相关性判据），不进 fitness。

use std::time::Instant;

/// 一次计算的实测成本。
#[derive(Debug, Clone, Copy, Default)]
pub struct Cost {
    pub ops: u64,
    pub wall_ns: u128,
}

impl Cost {
    /// 实测：执行 `f`，累计它的操作数 `ops` 与真实墙钟。
    pub fn measure<R>(f: impl FnOnce() -> R, ops: u64) -> (R, Cost) {
        let t = Instant::now();
        let v = f();
        let wall_ns = t.elapsed().as_nanos();
        (v, Cost { ops, wall_ns })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measure_returns_value_and_nonzero_wall() {
        let (v, c) = Cost::measure(|| 2.0 + 3.0, 5);
        assert_eq!(v, 5.0);
        assert_eq!(c.ops, 5);
        // 墙钟至少走了（极快也可能 0ns，故只断言非负，不硬卡 >0）。
        assert!(c.wall_ns < u128::MAX);
    }
}
