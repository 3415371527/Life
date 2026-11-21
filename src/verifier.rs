//! 校验器（verifier）：外部验证者，签发授信证明（带 nonce 防重放）。
//!
//! 对应 NORTH-STAR v5 的 L2「收入只能来自**外部可验证**回报」的"可验证性 + 不可重放"：
//! - `Verifier` 持有 ed25519 私钥（仅其进程内有），可 `sign_credit` 签发带 nonce 的授信证明。
//! - `FoodLedger` 只持**公钥**，`credit` 时验签 + 查 nonce——没有有效签名、或 nonce 已用 ⇒ 拒绝。
//! - organism（soma/coupling）只见 `FoodTap`，**没有私钥、无法构造有效签名**，也无法伪造 nonce 重放。

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use rand::rngs::OsRng;

/// 外部验证者：持有私钥（私钥不离开本结构体）。
pub struct Verifier {
    signing_key: SigningKey,
    pub verifying_key: VerifyingKey,
}

impl Verifier {
    /// 生成新验证者（真随机私钥，生产路径）。
    pub fn generate() -> Self {
        let signing_key = SigningKey::generate(&mut OsRng);
        let verifying_key = signing_key.verifying_key();
        Self {
            signing_key,
            verifying_key,
        }
    }

    /// 从固定 32 字节种子构造（**仅测试用**，确定性复现）。
    #[cfg(test)]
    pub fn from_seed(seed: [u8; 32]) -> Self {
        let signing_key = SigningKey::from_bytes(&seed);
        let verifying_key = signing_key.verifying_key();
        Self {
            signing_key,
            verifying_key,
        }
    }

    /// 签发授信证明（只有持私钥者能签）。nonce 由调用方提供（防重放）。
    pub fn sign_credit(&self, amount: f64, nonce: u64) -> CreditProof {
        let msg = credit_message(amount, nonce);
        let signature = self.signing_key.sign(&msg);
        CreditProof {
            amount,
            nonce,
            signature,
        }
    }
}

/// 签名消息：金额（8 字节）+ nonce（8 字节），共 16 字节。
/// -0.0 规范化为 +0.0；NaN 由 `verify` 的合法性检查拒绝。
/// 公开供 verifier 子进程与主进程共用（IPC 两端必须用同一消息格式）。
pub fn credit_message(amount: f64, nonce: u64) -> [u8; 16] {
    let mut msg = [0u8; 16];
    let canonical = if amount == 0.0 { 0.0 } else { amount };
    msg[0..8].copy_from_slice(&canonical.to_bits().to_be_bytes());
    msg[8..16].copy_from_slice(&nonce.to_be_bytes());
    msg
}

/// 授信证明：金额 + nonce + 签名。
///
/// 字段公开（organism 可伪造），但 `FoodLedger` 验签 + 查 nonce——只有 `Verifier` 私钥签出、
/// 且 nonce 未用过的才通过。
#[derive(Debug, Clone, PartialEq)]
pub struct CreditProof {
    pub amount: f64,
    pub nonce: u64,
    signature: Signature,
}

impl CreditProof {
    /// 从已签好的签名构造证明（供 `VerifierProcess` 把 IPC 拿到的签名组装成 proof）。
    /// 生产路径 organism 无法调用：它拿不到有效签名（私钥在独立进程）。
    pub fn from_signature(amount: f64, nonce: u64, signature: Signature) -> Self {
        Self {
            amount,
            nonce,
            signature,
        }
    }

    /// 用公钥验证本证明是否由对应私钥签发（金额 + nonce），且金额合法。
    pub fn verify(&self, verifying_key: &VerifyingKey) -> bool {
        if !(self.amount.is_finite() && self.amount > 0.0) {
            return false;
        }
        let msg = credit_message(self.amount, self.nonce);
        verifying_key.verify_strict(&msg, &self.signature).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 有效证明通过验签。
    #[test]
    fn valid_proof_verifies() {
        let v = Verifier::from_seed([7u8; 32]);
        let proof = v.sign_credit(50.0, 1);
        assert!(proof.verify(&v.verifying_key));
    }

    /// 伪造证明被拒：不同私钥签的证明，用本验证者的公钥验不过。
    #[test]
    fn forged_proof_fails() {
        let v = Verifier::from_seed([1u8; 32]);
        let attacker = Verifier::from_seed([2u8; 32]);
        let forged = attacker.sign_credit(50.0, 1);
        assert!(!forged.verify(&v.verifying_key));
    }

    /// 金额为负/NaN 的证明即使签名有效也拒（金额不合法）。
    #[test]
    fn negative_amount_rejected() {
        let v = Verifier::from_seed([3u8; 32]);
        let neg = v.sign_credit(-10.0, 1);
        assert!(!neg.verify(&v.verifying_key));
        let nan = v.sign_credit(f64::NAN, 1);
        assert!(!nan.verify(&v.verifying_key));
    }
}
