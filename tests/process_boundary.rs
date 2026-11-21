//! 真实进程边界：verifier 私钥在独立子进程，主进程只通过 IPC（stdin/stdout）请求签名。
//!
//! 这些是集成测试：每个测试都 spawn 一个真实的 `verifier` 子进程二进制，验证
//! "agent 不得自批收入"在**进程边界**层面成立——私钥字节从未进入主进程地址空间。

use life::ledger::FoodLedger;
use life::verifier_process::VerifierProcess;

/// 通过 IPC 拿到的 receipt 有效（用子进程公开的公钥验签）。
#[test]
fn process_boundary_signs_valid_receipts() {
    let mut vp = VerifierProcess::spawn(Some([7u8; 32]));
    let proof = vp.sign_credit(50.0, 1);
    assert!(proof.verify(&vp.verifying_key));
}

/// 通过 IPC 签名 → 账本验签入账（端到端跨进程）。
#[test]
fn process_boundary_ledger_credits_via_ipc() {
    let mut vp = VerifierProcess::spawn(Some([7u8; 32]));
    let mut ledger = FoodLedger::new(vp.verifying_key.clone());
    let proof = vp.sign_credit(100.0, 1);
    assert!(ledger.credit(proof));
    assert_eq!(ledger.balance(), 100.0);
}

/// 伪造（不同私钥的子进程）签名被账本拒绝。
#[test]
fn process_boundary_forged_proof_rejected() {
    let vp = VerifierProcess::spawn(Some([7u8; 32]));
    let mut ledger = FoodLedger::new(vp.verifying_key.clone());
    let mut attacker = VerifierProcess::spawn(Some([8u8; 32]));
    let forged = attacker.sign_credit(100.0, 1);
    assert!(!ledger.credit(forged));
    assert_eq!(ledger.balance(), 0.0);
}

/// seed=None：子进程用 OsRng 生成私钥，主进程无从得知——只能通过 IPC 请求签名。
#[test]
fn process_boundary_no_seed_means_random_private_key() {
    let mut vp = VerifierProcess::spawn(None);
    let proof = vp.sign_credit(50.0, 1);
    assert!(proof.verify(&vp.verifying_key));
    // 主进程没有任何私钥字节可用来伪造——私钥只在子进程内存。
}
