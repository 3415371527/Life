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
///
/// 身份 vs 评价分离（codex 三审反复点名的坍缩）：
/// - `stimulus_id` = 内容身份键（「摸石头」≠「摸树」，即使 valence/action 相同）。
/// - `valence`/`action`/`next_valence` = 评价元数据（当时感受 / 做了什么 / 后果）。
/// 三数是评价不是身份；身份丢了，「是哪个刺激预测了后果」就学不到。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Episode {
    /// 刺激身份键（0 = 无特定刺激/通用）。
    pub stimulus_id: u32,
    /// 当时的体感效价（内容的关键维度，上下文）。
    pub valence: f64,
    /// 当时的派生目标。
    pub goal: Goal,
    /// 实际执行的动作。
    pub action: Action,
    /// 动作后的后果效价（下一 tick 的体感效价）；供阿莱耶识「熏习」作价签（业力）。
    pub next_valence: f64,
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

    /// 按身份 + 效价召回：只匹配同一 `stimulus_id` 下效价最近的记忆。
    /// 无同身份记忆时返回 `None`（= 新刺激），**不回退**纯效价——否则身份缺失时
    /// 又坍缩回「摸石头=摸树」（codex 一审④：fallback 跨身份混同是撤保证不是兜底）。
    pub fn recall_id(&self, valence: f64, stimulus_id: u32) -> Option<&Episode> {
        self.episodes
            .iter()
            .filter(|e| e.stimulus_id == stimulus_id)
            .min_by(|a, b| {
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
            stimulus_id: 0,
            valence,
            goal,
            action,
            next_valence: valence,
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

    /// 身份键（codex 三审「身份 vs 评价坍缩」）：同效价同动作但不同 stimulus_id 的两条记忆，
    /// `recall_id` 能按身份区分，不会互相混淆。
    #[test]
    fn recall_id_distinguishes_stimuli() {
        let mut m = Memory::new(8);
        m.record(Episode {
            stimulus_id: 1, // 摸石头
            valence: 0.0,
            goal: Goal::Explore,
            action: Action::Explore,
            next_valence: 0.0,
        });
        m.record(Episode {
            stimulus_id: 2, // 摸树（同效价同动作）
            valence: 0.0,
            goal: Goal::Explore,
            action: Action::Explore,
            next_valence: 0.0,
        });
        // 按身份 1 召回，命中石头，不命中树。
        assert_eq!(m.recall_id(0.0, 1).map(|e| e.stimulus_id), Some(1));
        // 按身份 2 召回，命中树。
        assert_eq!(m.recall_id(0.0, 2).map(|e| e.stimulus_id), Some(2));
        // 无同身份记忆（身份 3 从没出现过）→ 返回 None（新刺激），不回退跨身份混同。
        assert_eq!(m.recall_id(0.0, 3), None);
    }
}
