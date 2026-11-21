//! 迭代囚徒困境（IPD）+ 进化稳定策略（ESS）。
//!
//! 教科书级复刻（博弈论 / Axelrod 1984）：囚徒困境收益矩阵 T>R>P>S，
//! 迭代博弈累积收益，进化稳定策略（ESS）= 种群不可被小比例突变入侵。
//! 复刻三种策略：AlwaysCooperate（总合作）、AlwaysDefect（总背叛）、TitForTat（以牙还牙）。

/// 策略：true = 合作，false = 背叛。
pub trait Strategy {
    fn name(&self) -> &'static str;
    /// 基于双方历史决定下一步（opp_history = 对手历史，my_history = 自己历史）。
    fn play(&mut self, opp_history: &[bool], my_history: &[bool]) -> bool;
}

/// 总合作。
#[derive(Debug, Clone, Copy, Default)]
pub struct AlwaysCooperate;

impl Strategy for AlwaysCooperate {
    fn name(&self) -> &'static str {
        "AlwaysCooperate"
    }
    fn play(&mut self, _opp: &[bool], _my: &[bool]) -> bool {
        true
    }
}

/// 总背叛。
#[derive(Debug, Clone, Copy, Default)]
pub struct AlwaysDefect;

impl Strategy for AlwaysDefect {
    fn name(&self) -> &'static str {
        "AlwaysDefect"
    }
    fn play(&mut self, _opp: &[bool], _my: &[bool]) -> bool {
        false
    }
}

/// 以牙还牙：第一步合作，之后复制对手上一步。
#[derive(Debug, Clone, Copy, Default)]
pub struct TitForTat;

impl Strategy for TitForTat {
    fn name(&self) -> &'static str {
        "TitForTat"
    }
    fn play(&mut self, opp_history: &[bool], _my: &[bool]) -> bool {
        opp_history.last().copied().unwrap_or(true)
    }
}

/// 单次博弈收益：标准囚徒困境 R=3（合作/合作）、T=5（背叛/合作）、S=0（合作/背叛）、P=1（背叛/背叛）。
pub fn payoff(a: bool, b: bool) -> (i32, i32) {
    match (a, b) {
        (true, true) => (3, 3),
        (true, false) => (0, 5),
        (false, true) => (5, 0),
        (false, false) => (1, 1),
    }
}

/// 迭代博弈 `rounds` 轮，返回双方累积收益。
pub fn play_rounds(
    a: &mut impl Strategy,
    b: &mut impl Strategy,
    rounds: usize,
) -> (i32, i32) {
    let mut ah = Vec::new();
    let mut bh = Vec::new();
    let mut sa = 0;
    let mut sb = 0;
    for _ in 0..rounds {
        let ca = a.play(&bh, &ah);
        let cb = b.play(&ah, &bh);
        let (pa, pb) = payoff(ca, cb);
        sa += pa;
        sb += pb;
        ah.push(ca);
        bh.push(cb);
    }
    (sa, sb)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 背叛诱惑：D vs C 的收益 > C vs C 的收益（T > R）。
    #[test]
    fn defection_tempts_cooperator() {
        let (c, d) = payoff(true, false);
        assert_eq!((c, d), (0, 5), "合作 vs 背叛 = (0, 5)");
        let (cc, _) = payoff(true, true);
        assert!(d > cc, "背叛诱惑 T > R");
    }

    /// 以牙还牙抵抗背叛入侵：TFT 种群中，Defect 入侵者收益 ≤ TFT 成员收益。
    #[test]
    fn tit_for_tat_resists_defection() {
        let rounds = 10;
        let mut tft = TitForTat::default();
        let mut tft2 = TitForTat::default();
        let (tft_vs_tft, _) = play_rounds(&mut tft, &mut tft2, rounds);

        let mut defector = AlwaysDefect::default();
        let mut tft3 = TitForTat::default();
        let (defect_vs_tft, _) = play_rounds(&mut defector, &mut tft3, rounds);

        assert!(
            defect_vs_tft <= tft_vs_tft,
            "TFT 应抵抗背叛入侵：TFT成员 {} vs 背叛入侵者 {}",
            tft_vs_tft,
            defect_vs_tft
        );
    }

    /// 合作种群可被背叛入侵：AlwaysCooperate 种群中，Defect 入侵者收益更高。
    #[test]
    fn cooperate_is_invadable_by_defect() {
        let rounds = 10;
        let mut coop = AlwaysCooperate::default();
        let mut coop2 = AlwaysCooperate::default();
        let (coop_vs_coop, _) = play_rounds(&mut coop, &mut coop2, rounds);

        let mut defector = AlwaysDefect::default();
        let mut coop3 = AlwaysCooperate::default();
        let (defect_vs_coop, _) = play_rounds(&mut defector, &mut coop3, rounds);

        assert!(
            defect_vs_coop > coop_vs_coop,
            "背叛应能入侵合作种群：合作成员 {} vs 背叛入侵者 {}",
            coop_vs_coop,
            defect_vs_coop
        );
    }
}
