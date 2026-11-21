//! 记忆（memory）：记忆流 + 内容特异检索。
//!
//! 对应 P6「记忆 = 内容特异 + 可遗传」。本步落地**内容特异**：
//! - `Episode`：一次经历（体感效价 + 目标 + 动作）。
//! - `Memory`：有界记忆流，`recall` 按效价相似度检索——**不同内容可判别**，
//!   不像旧项目"64 维 FNV-1a 嵌入下内容特异不可判别"（撞成一团）。
//! "可遗传"（记忆影响下一代行为）待 evolve 的自复制/谱系。

use crate::mind::Goal;
use crate::soma::Action;

/// 一段记忆：一次经历。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Episode {
    /// 当时的体感效价（内容的关键维度）。
    pub valence: f64,
    /// 当时的派生目标。
    pub goal: Goal,
    /// 实际执行的动作。
    pub action: Action,
}

/// 记忆流：有界环形缓冲。
#[derive(Debug, Clone, PartialEq)]
pub struct Memory {
    episodes: Vec<Episode>,
    capacity: usize,
}

impl Memory {
    pub fn new(capacity: usize) -> Self {
        Self {
            episodes: Vec::new(),
            capacity: capacity.max(1),
        }
    }

    pub fn len(&self) -> usize {
        self.episodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.episodes.is_empty()
    }

    /// 追加一段记忆；超过容量丢弃最旧（环形）。
    pub fn record(&mut self, episode: Episode) {
        if self.episodes.len() >= self.capacity {
            self.episodes.remove(0);
        }
        self.episodes.push(episode);
    }

    /// 内容特异检索：返回效价最接近 `valence` 的一条记忆。
    /// 内容可判别——不同效价的记忆不会互相混淆。
    pub fn recall(&self, valence: f64) -> Option<&Episode> {
        self.episodes.iter().min_by(|a, b| {
            (a.valence - valence)
                .abs()
                .partial_cmp(&(b.valence - valence).abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    }

    /// 语义查询：是否存在满足谓词的记忆（非最近邻，而是按内容谓词）。
    /// 用于"记忆影响行为"——比如"有没有过低效价探索的危险经历"。
    pub fn any(&self, predicate: impl Fn(&Episode) -> bool) -> bool {
        self.episodes.iter().any(predicate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ep(valence: f64, goal: Goal, action: Action) -> Episode {
        Episode {
            valence,
            goal,
            action,
        }
    }

    /// 内容特异：recall 检索到效价最接近的记忆，而非任意一条。
    #[test]
    fn content_specific_recall() {
        let mut m = Memory::new(8);
        m.record(ep(-50.0, Goal::Recover, Action::Eat));
        m.record(ep(50.0, Goal::Explore, Action::Explore));

        // 查询 -45，应命中 -50 的记忆（不是 +50）。
        assert_eq!(m.recall(-45.0).map(|e| e.valence), Some(-50.0));
        // 查询 +40，应命中 +50 的记忆。
        assert_eq!(m.recall(40.0).map(|e| e.valence), Some(50.0));
    }

    /// 有界：超过容量丢弃最旧。
    #[test]
    fn bounded_stream() {
        let mut m = Memory::new(2);
        m.record(ep(-50.0, Goal::Recover, Action::Eat));
        m.record(ep(0.0, Goal::Homeostasis, Action::Rest));
        m.record(ep(50.0, Goal::Explore, Action::Explore));
        assert_eq!(m.len(), 2);
        // 最旧的 -50 已被丢弃，recall(-45) 不再命中 -50。
        assert_ne!(m.recall(-45.0).map(|e| e.valence), Some(-50.0));
    }

    /// 空记忆 recall 返回 None。
    #[test]
    fn empty_recall_is_none() {
        let m = Memory::new(4);
        assert!(m.recall(0.0).is_none());
    }
}
