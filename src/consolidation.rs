//! 记忆巩固（consolidation）：把「重复想起 → 升级」接到 alaya 熏习 + SNN 时间码。
//!
//! 机制（业主口径）：
//! - 一条记忆被「想起」（回忆）→ SNN 发一个脉冲（一次想起 = 一个脉冲，时间码载体）。
//! - 同时 alaya 慢累积（熏习）这条记忆的 salience（跨代慢先验）。
//! - salience 跨过阈值 → level 升一级 → 遗忘期变长。
//! 这就是「影响心情 → 重复想起 → 记得越牢」。

use crate::alaya::AlayaVijnana;
use crate::memory::Episode;
use crate::mind::Goal;
use crate::snn::LifNeuron;
use crate::soma::Action;

/// 一条可被回忆的记忆（身份键 + 评价元数据 + 重要性等级 + 累积 salience）。
///
/// 身份 vs 评价分离（codex 一审④/二审②/三审④ 反复点名的坍缩）：
/// - `stimulus_id` = 内容身份键（「摸石头」≠「摸树」，即使 valence/action 相同）。
/// - `valence`/`action`/`next_valence` = 评价元数据（这个刺激当时是什么感受、做了什么、后果如何）。
/// 三数是评价，不是身份；身份丢了，「是哪个刺激预测了后果」就学不到。
#[derive(Debug, Clone)]
pub struct MemoryItem {
    /// 刺激身份键（0 = 无特定刺激/通用）。
    pub stimulus_id: u32,
    /// 当时的体感效价（评价元数据）。
    pub valence: f64,
    /// 后果效价（生存后果，评价元数据）。
    pub next_valence: f64,
    /// 当时执行的动作（评价元数据）。
    pub action: Action,
    /// 重要性等级 0..=3（0=过眼就忘，3=最难忘）。
    pub level: u8,
    /// 累积的「想起强度」（salience）。
    pub salience: f64,
}

/// 共振带：当前效价与记忆效价差 < 此值 → 共振（想起）。
const RESONANCE_BAND: f64 = 20.0;
/// 每升一级需要的 salience。
const SALIENCE_PER_LEVEL: f64 = 3.0;
/// 等级上限。
const MAX_LEVEL: u8 = 3;

/// 巩固器：alaya（慢累积）+ SNN（一次想起 = 一个脉冲）。
pub struct Consolidator {
    pub alaya: AlayaVijnana,
    pub neuron: LifNeuron,
    /// 累计的脉冲数（= 累计「想起」次数）。
    pub recall_spikes: u64,
}

impl MemoryItem {
    /// 由「身份 + 评价」构造一条记忆，初始 level = 0（等级由「回忆→升级」逐步累积）。
    pub fn new(stimulus_id: u32, valence: f64, action: Action, next_valence: f64) -> Self {
        Self {
            stimulus_id,
            valence,
            next_valence,
            action,
            level: 0,
            salience: 0.0,
        }
    }
}

impl Consolidator {
    pub fn new() -> Self {
        Self {
            alaya: AlayaVijnana::default(),
            neuron: LifNeuron::new(1.0, 0.0, 0),
            recall_spikes: 0,
        }
    }

    /// 尝试回忆：当前效价与记忆效价共振则「想起」——发一个 SNN 脉冲、熏习 alaya、
    /// 累加 salience，跨阈值升 level。返回「是否想起」。
    ///
    /// 熏习的价签用记忆**自身**的后果 `item.next_valence`（生存后果），不是当前效价——
    /// 这是「是哪个刺激预测了后果」的偶然性信息，身份键 `stimulus_id` 区分不同刺激。
    pub fn recall(&mut self, item: &mut MemoryItem, current_valence: f64) -> bool {
        let resonance = (item.valence - current_valence).abs();
        if resonance >= RESONANCE_BAND {
            return false; // 不共振，没想起
        }
        let strength = 1.0 - resonance / RESONANCE_BAND; // 越近越强
        // 1. SNN：一次想起 = 一个脉冲（时间码）。
        if self.neuron.step(strength).is_some() {
            self.recall_spikes += 1;
        }
        // 2. alaya 熏习：慢累积这条记忆的后果价签（跨代先验）。
        self.alaya.perfume(&Episode {
            stimulus_id: item.stimulus_id,
            valence: item.valence,
            goal: Goal::Homeostasis,
            action: item.action,
            next_valence: item.next_valence,
        });
        // 3. salience 累积 + 升 level（封顶）。
        item.salience += strength;
        while item.salience >= SALIENCE_PER_LEVEL && item.level < MAX_LEVEL {
            item.level += 1;
            item.salience -= SALIENCE_PER_LEVEL;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 不共振 → 没想起（level 不变）。
    #[test]
    fn no_resonance_no_recall() {
        let mut c = Consolidator::new();
        let mut item = MemoryItem::new(1, -60.0, Action::Explore, 0.0);
        let recalled = c.recall(&mut item, 60.0); // 效价差 120 > 20 → 不共振
        assert!(!recalled);
        assert_eq!(item.level, 0);
        assert_eq!(c.recall_spikes, 0);
    }

    /// 共振 → 想起 → 反复想起 → level 升到最高。
    #[test]
    fn repeated_recall_raises_level() {
        let mut c = Consolidator::new();
        let mut item = MemoryItem::new(1, -60.0, Action::Explore, -100.0);
        for _ in 0..10 {
            assert!(c.recall(&mut item, -60.0)); // 完全共振（strength=1.0）
        }
        assert_eq!(item.level, 3, "反复想起应升到最高");
        assert!(c.recall_spikes > 0, "SNN 应有脉冲");
        // alaya 被熏习（慢累积该记忆的后果价签，next_valence=-100 → 强负）。
        assert!(c.alaya.bias(-60.0, Action::Explore) < 0.0, "alaya 应熏习了该记忆");
    }

    /// level 封顶 3。
    #[test]
    fn level_capped_at_three() {
        let mut c = Consolidator::new();
        let mut item = MemoryItem::new(2, 0.0, Action::Rest, 0.0);
        for _ in 0..100 {
            c.recall(&mut item, 0.0);
        }
        assert_eq!(item.level, 3);
    }

    /// 身份键（codex 一审④/二审②/三审④ 的「身份 vs 评价坍缩」）：
    /// 同效价同动作但不同 stimulus_id 的两条记忆相互独立——反复想起石头，树不跟着升级。
    #[test]
    fn identity_distinguishes_stimuli() {
        let mut c = Consolidator::new();
        let mut rock = MemoryItem::new(1, 0.0, Action::Explore, 0.0); // 摸石头
        let tree = MemoryItem::new(2, 0.0, Action::Explore, 0.0); // 摸树（同效价同动作）
        // 反复「想起」石头（stimulus_id=1）。
        for _ in 0..10 {
            c.recall(&mut rock, 0.0);
        }
        assert_eq!(rock.level, 3, "石头反复想起应升到最高");
        assert_eq!(tree.level, 0, "树没被想起，level 应保持 0（身份可分，不坍缩）");
        assert_ne!(rock.stimulus_id, tree.stimulus_id);
    }
}
