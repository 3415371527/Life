//! 账本（ledger）：外部可验证收入。食物是唯一的能量来源。
//!
//! 对应 NORTH-STAR v5 的 L2「收入只能来自外部**可验证**回报」——四层落地：
//! 1. **能力分离**（API 边界）：organism 只持 `FoodTap`（`try_eat` + `balance`），
//!    **没有 credit 方法**。
//! 2. **密码学可验证**（签名）：`FoodLedger` 只持公钥，`credit` 验签。
//! 3. **防重放**（nonce）：同一 nonce 只能授信一次。
//! 4. **定点精确**（i128）：金额用千分位整数存储，`supply + consumed == 累计授信` **精确成立**，
//!    无 f64 累计误差（`0.1 + 0.2 ≠ 0.3` 这类浮点漂移不会发生）。

use std::collections::HashSet;

use ed25519_dalek::VerifyingKey;

use crate::verifier::CreditProof;

/// 定点比例：1 食物 = SCALE 单位（千分位，避免 f64 累计误差）。
pub const SCALE: i128 = 1000;

/// 外部可验证的账本（append-only 双栏：供给 + 已消费，定点整数）。
/// 只持公钥；授信必须提供有效 `CreditProof`（由 `Verifier` 私钥签发），且 nonce 未用过（防重放）。
#[derive(Debug, Clone, PartialEq)]
pub struct FoodLedger {
    /// 供给（千分位整数，1 食物 = 1000）。
    supply: i128,
    /// 已消费（千分位整数）。
    consumed: i128,
    verifying_key: VerifyingKey,
    /// 已消费的 nonce（防重放：同一证明不能重复授信）。
    used_nonces: HashSet<u64>,
}

impl FoodLedger {
    /// 以验证者公钥建账本（默认余额 0）。
    pub fn new(verifying_key: VerifyingKey) -> Self {
        Self {
            supply: 0,
            consumed: 0,
            verifying_key,
            used_nonces: HashSet::new(),
        }
    }

    /// 当前剩余供给（organism 可吃的上限，f64 视图）。
    pub fn balance(&self) -> f64 {
        self.supply as f64 / SCALE as f64
    }

    /// 累计被取食的量（f64 视图）。
    pub fn consumed(&self) -> f64 {
        self.consumed as f64 / SCALE as f64
    }

    /// 供给的定点整数（千分位，用于精确守恒验证）。
    pub fn supply_milli(&self) -> i128 {
        self.supply
    }

    /// 已消费的定点整数（千分位）。
    pub fn consumed_milli(&self) -> i128 {
        self.consumed
    }

    /// 授信：验签 + nonce 未用过才入账。返回是否成功。
    /// - 无效证明（伪造 / 负金额 / NaN）⇒ 拒绝。
    /// - nonce 已用（重放）⇒ 拒绝。
    pub fn credit(&mut self, proof: CreditProof) -> bool {
        if !proof.verify(&self.verifying_key) {
            return false;
        }
        if !self.used_nonces.insert(proof.nonce) {
            return false; // nonce 已用：重放攻击
        }
        self.supply += (proof.amount * SCALE as f64).round() as i128;
        true
    }

    /// 发放 organism 的取食能力（`FoodTap`）。
    pub fn tap(&mut self) -> FoodTap<'_> {
        FoodTap { ledger: self }
    }
}

/// organism 的取食能力：只能 `try_eat`（消费）+ `balance`（查余额）。
/// **没有 credit 方法**——organism 物理上无法自批收入。
pub struct FoodTap<'a> {
    ledger: &'a mut FoodLedger,
}

impl<'a> FoodTap<'a> {
    /// 当前可吃余额（f64 视图）。
    pub fn balance(&self) -> f64 {
        self.ledger.supply as f64 / SCALE as f64
    }

    /// 取食：只减不增，不透支；NaN / 负值视为 0。
    /// 内部定点整数运算（精确），返回实际吃到的 f64 量。
    pub fn try_eat(&mut self, amount: f64) -> f64 {
        let amount_milli = if amount.is_finite() && amount > 0.0 {
            (amount * SCALE as f64).round() as i128
        } else {
            0
        };
        let eaten = self.ledger.supply.min(amount_milli);
        self.ledger.supply -= eaten;
        self.ledger.consumed += eaten;
        eaten as f64 / SCALE as f64
    }
}

/// 测试/演示辅助：用固定测试密钥建账本并授信 `supply`。
/// `#[cfg(test)]`：生产构建不存在——生产授信必须由外部 `Verifier` 签名（`credit`）。
#[cfg(test)]
pub fn test_funded(supply: f64) -> FoodLedger {
    let verifier = crate::verifier::Verifier::from_seed([42u8; 32]);
    let mut ledger = FoodLedger::new(verifier.verifying_key.clone());
    ledger.simulation_fund(supply);
    ledger
}

#[cfg(test)]
impl FoodLedger {
    /// 测试/模拟辅助：直接注资（绕过签名验证，仅"模拟环境提供食物"用，非生产路径）。
    /// 生产授信必须走 `credit`（验签 + nonce）。
    pub fn simulation_fund(&mut self, supply: f64) {
        self.supply += (supply * SCALE as f64).round() as i128;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verifier::Verifier;

    /// 守恒不变量：余额 + 已消费 == 累计有效授信。
    #[test]
    fn conservation_invariant() {
        let v = Verifier::from_seed([1u8; 32]);
        let mut l = FoodLedger::new(v.verifying_key.clone());
        assert!(l.credit(v.sign_credit(100.0, 1)));
        {
            let mut tap = l.tap();
            tap.try_eat(30.0);
            tap.try_eat(5.0);
            tap.try_eat(1000.0); // 请求超出供给，只吃到剩余
        }
        assert_eq!(l.balance(), 0.0);
        assert_eq!(l.consumed(), 100.0);
        assert_eq!(l.balance() + l.consumed(), 100.0);
    }

    /// 定点精确守恒：100 次 0.001 授信，总量精确 = 100 milli（f64 会漂移）。
    #[test]
    fn conservation_is_exact_in_fixed_point() {
        let v = Verifier::from_seed([9u8; 32]);
        let mut l = FoodLedger::new(v.verifying_key.clone());
        for i in 0..100 {
            assert!(l.credit(v.sign_credit(0.001, i as u64)));
        }
        // 100 × 0.001 = 100 milli，整数精确。
        assert_eq!(l.supply_milli(), 100);
        assert_eq!(l.consumed_milli(), 0);
    }

    /// 默认余额 0：无免费食物。
    #[test]
    fn default_balance_is_zero() {
        let v = Verifier::from_seed([2u8; 32]);
        let l = FoodLedger::new(v.verifying_key.clone());
        assert_eq!(l.balance(), 0.0);
    }

    /// 伪造授信被拒（"agent 不得自批收入"的密码学保证）。
    #[test]
    fn forged_credit_rejected() {
        let v = Verifier::from_seed([3u8; 32]);
        let mut l = FoodLedger::new(v.verifying_key.clone());
        let attacker = Verifier::from_seed([4u8; 32]);
        assert!(!l.credit(attacker.sign_credit(100.0, 1)));
        assert_eq!(l.balance(), 0.0);
    }

    /// 负金额 / NaN 授信被拒（金额不合法，即使签名有效）。
    #[test]
    fn invalid_amount_rejected() {
        let v = Verifier::from_seed([5u8; 32]);
        let mut l = FoodLedger::new(v.verifying_key.clone());
        assert!(!l.credit(v.sign_credit(-10.0, 1)));
        assert!(!l.credit(v.sign_credit(f64::NAN, 2)));
        assert_eq!(l.balance(), 0.0);
    }

    /// 有效授信后取食只减不增。
    #[test]
    fn food_is_finite() {
        let v = Verifier::from_seed([6u8; 32]);
        let mut l = FoodLedger::new(v.verifying_key.clone());
        assert!(l.credit(v.sign_credit(50.0, 1)));
        let mut tap = l.tap();
        let eaten = tap.try_eat(20.0);
        assert_eq!(eaten, 20.0);
        assert_eq!(tap.balance(), 30.0);
    }

    /// 空账本取食返回 0。
    #[test]
    fn empty_food_yields_zero() {
        let v = Verifier::from_seed([7u8; 32]);
        let mut l = FoodLedger::new(v.verifying_key.clone());
        let mut tap = l.tap();
        assert_eq!(tap.try_eat(30.0), 0.0);
    }

    /// 重放防护：同一 nonce 的证明只能授信一次，第二次被拒。
    #[test]
    fn replay_rejected() {
        let v = Verifier::from_seed([8u8; 32]);
        let mut l = FoodLedger::new(v.verifying_key.clone());
        let proof = v.sign_credit(100.0, 1);
        assert!(l.credit(proof.clone())); // 首次成功
        assert!(!l.credit(proof)); // 重放被拒
        assert_eq!(l.balance(), 100.0); // 余额未变
    }
}
