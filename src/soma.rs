//! 代谢体（soma）：会饿会死、有生物本能、死亡不可复活、代谢操作闭合。
//!
//! 对应 NORTH-STAR v5 的体侧，吸收自创生 / 广义稳态（见 FRONTIER-SURVEY.md §2/§5）。
//!
//! 落地边界（诚实版，按二路评审校正）：
//! - **会饿**：持续代谢衰减（decay）。
//! - **会死**：三种真实死因——①能量 ≤ 0（饿死/致命一击）②年龄 > `MAX_AGE`（衰老）③出生即死。
//!   慢饿在"食物可得 + 有本能"下不会死（这是自保本能的意义），但衰老死亡让"会死"成为
//!   默认世界里的自然必然，而非仅靠外部极端。
//! - **死亡不可复活**：死后 `metabolize` no-op，无复活 API。
//! - **本能不可删（真性质，非话术）**：本能门**下沉在 `metabolize` 内部**——这是能量变更的
//!   唯一入口，任何调用方（脑/agent/coupling）传任何动作，濒死时都被强制覆盖为进食，
//!   **不存在绕过路径**（没有"关掉本能"的开关/字段/参数）。
//! - **脑可调制，不能删**：`modulate_instinct` 只能把自保阈值钳到 `[0, 默认阈值]`——
//!   可"压抑到极限"（延迟自保），但下限钳 0，无法设负值（=删除）。
//! - **能量不凭空产生（L2 外部可验证回报已落地）**：`Eat` 只能从外部 `FoodTap` 取食，
//!   取多少吃多少（`metabolize` 接收 `&mut FoodTap`）。空账本 ⇒ 吃 0 ⇒ 本能也救不了（会饿死）。
//!
//! 尚未落地（下一步 verifier/环境）：L1「自创生/代谢闭合」的强形式（私有字段只是封装，不等于自创生）、
//! 账本授信的密码学可验证性（签名/证明）。

use crate::ledger::FoodTap;

/// 稳态设定点（FEP 的稳态先验）：偏离它 = 自由能上升 = "饿/不适"。
pub const HOMEOSTATIC_SETPOINT: f64 = 100.0;
/// 能量上界（代谢有界：吃不能无限囤）。
pub const MAX_ENERGY: f64 = 200.0;
/// 死亡边界：能量 ≤ 0 即死。
pub const DEATH_THRESHOLD: f64 = 0.0;
/// 默认本能阈值：能量低于此触发濒死自保（强制进食）。
pub const STARVATION_INSTINCT_THRESHOLD: f64 = 25.0;
/// 衰老死亡：年龄超过此值必死（"会死"的自然必然）。
pub const MAX_AGE: u64 = 1000;

/// 动作的能量效应。
pub const EAT_GAIN: f64 = 30.0;
pub const EXPLORE_COST: f64 = 20.0;

/// 效价归一化：soma 效价尺度（能量偏离设定点，量纲 ≈ ±HOMEOSTATIC_SETPOINT）→ [-1, 1]。
/// 所有「喂给脑/联想/熏习」的效价/后果统一走这里，不再各机制各写魔法数 `100.0`。
/// 这是「各机制数值耦合统一」的唯一权威：alaya 熏习、SNN 电流、生成模型输入、pipeline feed、
/// minecraft_mind 反归一化都引用它。
pub fn normalize_valence(v: f64) -> f64 {
    v / HOMEOSTATIC_SETPOINT
}

/// 效价反归一化：[-1, 1] → soma 效价尺度。
pub fn denormalize_valence(v: f64) -> f64 {
    v * HOMEOSTATIC_SETPOINT
}

/// 代谢动作（体可执行的词汇表，脑→体通路的产物）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    /// 进食：恢复能量（有上界，且只能从外部账本取食）。
    Eat,
    /// 休息：不动，仅承受代谢衰减。
    Rest,
    /// 探索：消耗能量。
    Explore,
}

/// 代谢体：能量（私有）+ 年龄 + 生死（私有）+ 本能阈值（可调制不可删）。
#[derive(Debug, Clone)]
pub struct Soma {
    energy: f64,
    age: u64,
    alive: bool,
    /// 脑对本能的调制：濒死自保阈值，钳在 `[0, STARVATION_INSTINCT_THRESHOLD]`。
    /// 脑可压低（延迟自保），不可删（下限钳 0）。
    instinct_threshold: f64,
    /// 探索能量消耗（默认 EXPLORE_COST，可被审美选择塑形——探索强度越高越耗能）。
    explore_cost: f64,
}

impl Soma {
    /// 以给定能量出生。能量 ≤ 0 视为出生即死。
    pub fn new(energy: f64) -> Self {
        let energy = energy.clamp(DEATH_THRESHOLD, MAX_ENERGY);
        Self {
            energy,
            age: 0,
            alive: energy > DEATH_THRESHOLD,
            instinct_threshold: STARVATION_INSTINCT_THRESHOLD,
            explore_cost: EXPLORE_COST,
        }
    }

    pub fn energy(&self) -> f64 {
        self.energy
    }

    pub fn age(&self) -> u64 {
        self.age
    }

    pub fn is_dead(&self) -> bool {
        !self.alive
    }

    pub fn instinct_threshold(&self) -> f64 {
        self.instinct_threshold
    }

    /// 探索能量消耗（供测试/观测）。
    pub fn explore_cost(&self) -> f64 {
        self.explore_cost
    }

    /// 设定探索能量消耗（审美塑形：探索强度越高越耗能）。负值视为 0。
    pub fn set_explore_cost(&mut self, cost: f64) {
        self.explore_cost = cost.max(0.0);
    }

    /// 脑调制本能阈值：只能把自保阈值钳到 `[0, 默认阈值]`，**不能删**。
    /// 压抑到极限 = 阈值 0（能量 > 0 才自保）；设负值/超大值会被钳回，无法关闭本能。
    pub fn modulate_instinct(&mut self, threshold: f64) {
        self.instinct_threshold =
            threshold.clamp(DEATH_THRESHOLD, STARVATION_INSTINCT_THRESHOLD);
    }

    /// 应用代谢动作 + 衰减，推进 1 tick。**这是能量变更的唯一入口。**
    ///
    /// - 已死 ⇒ no-op（返回 `Action::Rest`）。
    /// - **本能门（下沉于此，不可删）**：濒死（`energy < instinct_threshold`）时，
    ///   传入的动作被**强制覆盖为 `Eat`**，任何调用方都无法绕过。
    /// - **进食只能从外部食物账本取食**（`food.try_eat`），取多少吃多少——无免费能量。
    /// - 进食受 `MAX_ENERGY` 上界。
    /// - 返回**实际生效**的动作（可能被本能覆盖）。
    /// - 衰减后能量 ≤ 0，或年龄 > `MAX_AGE` ⇒ 死。
    pub fn metabolize(&mut self, action: Action, decay: f64, food: &mut FoodTap) -> Action {
        if !self.alive {
            return Action::Rest;
        }

        // 本能门：濒死自保覆盖传入动作（不可删，位于唯一能量入口内部）。
        let effective = if self.energy < self.instinct_threshold {
            Action::Eat
        } else {
            action
        };

        match effective {
            Action::Eat => {
                // 取多少吃多少：空账本 → 吃 0 → 本能也救不了。
                let eaten = food.try_eat(EAT_GAIN);
                self.energy = (self.energy + eaten).min(MAX_ENERGY);
            }
            Action::Rest => {}
            Action::Explore => self.energy -= self.explore_cost,
        }

        self.energy -= decay;
        self.age += 1;

        if self.energy <= DEATH_THRESHOLD || self.age > MAX_AGE {
            self.energy = self.energy.max(DEATH_THRESHOLD);
            self.alive = false;
        }

        effective
    }

    /// 环境资源进食：直接增加能量（大世界里的"吃食物"，非外部验证收入）。
    /// 这是"生态"路径，区别于 `FoodLedger` 的"经济"路径（签名验证的收入）。
    /// 仍受 `MAX_ENERGY` 上界；已死时 no-op。
    pub fn add_energy(&mut self, amount: f64) {
        if !self.alive {
            return;
        }
        let amount = amount.max(0.0);
        self.energy = (self.energy + amount).min(MAX_ENERGY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::test_funded;

    /// 死亡不可逆：极端衰减压过本能致死，后续 metabolize 是 no-op，无复活路径。
    #[test]
    fn death_is_irreversible() {
        let mut s = Soma::new(30.0);
        let mut ledger = test_funded(0.0);
        assert!(!s.is_dead());

        // 极端衰减压过本能 → 死（本能 Eat 但账本空，净 -40，单调跌到 0）。
        for _ in 0..20 {
            if s.is_dead() {
                break;
            }
            let mut tap = ledger.tap();
            s.metabolize(Action::Rest, 40.0, &mut tap);
        }
        assert!(s.is_dead());
        assert_eq!(s.energy(), 0.0);

        let age_at_death = s.age();
        // 死后 metabolize no-op：能量/年龄冻结，且无复活路径。
        let mut tap = ledger.tap();
        s.metabolize(Action::Eat, 0.0, &mut tap);
        s.metabolize(Action::Rest, 0.0, &mut tap);
        assert_eq!(s.energy(), 0.0);
        assert_eq!(s.age(), age_at_death);
        assert!(s.is_dead());
    }

    /// 本能不可删（真性质）：濒死时，即使调用方传 `Rest`（想让它饿死），
    /// metabolize 内部也强制覆盖为 `Eat`，能量不降反升——绕过失败。
    #[test]
    fn instinct_enforced_inside_metabolize() {
        let mut s = Soma::new(20.0); // < 25 濒死
        let mut ledger = test_funded(100.0);
        let mut tap = ledger.tap();
        let effective = s.metabolize(Action::Rest, 0.0, &mut tap);
        assert_eq!(effective, Action::Eat); // 被本能覆盖
        assert!(s.energy() > 20.0); // 实际进食了，能量上升
    }

    /// 脑可调制不能删：阈值可压低，但钳到 [0, 默认阈值]，无法设负值删除本能。
    #[test]
    fn instinct_can_be_modulated_but_not_deleted() {
        let mut s = Soma::new(100.0);
        assert_eq!(s.instinct_threshold(), STARVATION_INSTINCT_THRESHOLD);

        s.modulate_instinct(10.0);
        assert_eq!(s.instinct_threshold(), 10.0);

        s.modulate_instinct(-999.0);
        assert_eq!(s.instinct_threshold(), DEATH_THRESHOLD);

        s.modulate_instinct(999.0);
        assert_eq!(s.instinct_threshold(), STARVATION_INSTINCT_THRESHOLD);
    }

    /// 能量有上界：进食不越界。
    #[test]
    fn eat_caps_at_max_energy() {
        let mut s = Soma::new(195.0);
        let mut ledger = test_funded(100.0);
        let mut tap = ledger.tap();
        s.metabolize(Action::Eat, 0.0, &mut tap);
        assert_eq!(s.energy(), MAX_ENERGY);
    }

    /// 无免费能量（L2 外部可验证回报）：默认空账本时 Eat 吃 0，能量不增。
    #[test]
    fn no_free_energy_when_food_empty() {
        let mut s = Soma::new(50.0);
        let mut ledger = test_funded(0.0); // 默认余额 0
        let mut tap = ledger.tap();
        s.metabolize(Action::Eat, 0.0, &mut tap);
        assert_eq!(s.energy(), 50.0); // 没吃到任何东西
    }

    /// 本能不能凭空造食物：濒死 + 空账本，本能强制 Eat 但吃 0，仍饿死。
    #[test]
    fn instinct_cannot_conjure_food() {
        let mut s = Soma::new(20.0); // 濒死
        let mut ledger = test_funded(0.0); // 空账本
        for _ in 0..60 {
            if s.is_dead() {
                break;
            }
            let mut tap = ledger.tap();
            s.metabolize(Action::Rest, 1.0, &mut tap);
        }
        assert!(s.is_dead(), "空账本下本能仍能续命：能量不守恒");
    }

    /// "会死"是真实的：极端代谢衰减可压过本能（慢饿自保兜不住环境恶化）。
    #[test]
    fn harsh_decay_overcomes_instinct() {
        let mut s = Soma::new(30.0);
        let mut ledger = test_funded(1000.0);
        // 衰减 40/tick：本能 Eat +30 再 -40 = 净 -10，仍单调跌到 0。
        for _ in 0..20 {
            if s.is_dead() {
                break;
            }
            let mut tap = ledger.tap();
            s.metabolize(Action::Rest, 40.0, &mut tap);
        }
        assert!(s.is_dead());
    }

    /// 探索消耗可塑形：set_explore_cost 改变 Explore 的实际能量消耗（非固定 EXPLORE_COST）。
    #[test]
    fn explore_cost_is_plastic() {
        let mut s = Soma::new(100.0);
        s.set_explore_cost(40.0);
        let mut ledger = test_funded(0.0);
        // 探索消耗 40（而非默认 20），衰减 0。
        s.metabolize(Action::Explore, 0.0, &mut ledger.tap());
        assert_eq!(s.energy(), 60.0);
    }

    /// 衰老死亡：即使能量充足、无衰减，年龄超 MAX_AGE 也必死（age 非装饰）。
    #[test]
    fn senescence_death() {
        let mut s = Soma::new(100.0);
        let mut ledger = test_funded(0.0);
        for _ in 0..=(MAX_AGE + 1) {
            if s.is_dead() {
                break;
            }
            let mut tap = ledger.tap();
            s.metabolize(Action::Rest, 0.0, &mut tap);
        }
        assert!(s.is_dead());
        assert!(s.age() > MAX_AGE);
    }
}
