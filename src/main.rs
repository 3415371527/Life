use life::aesthetics::Aesthetics;
use life::coupling::Coupling;
use life::ledger::FoodLedger;
use life::mind::{Goal, Mind};
use life::soma::{Action, HOMEOSTATIC_SETPOINT};
use life::verifier::Verifier;
use life::BANNER;

fn main() {
    println!("{BANNER}");
    println!("coupling → soma → ledger → verifier → mind(真反馈)\n");

    // 外部验证者生成密钥，签发授信；账本只持公钥验签。
    let verifier = Verifier::generate();
    let mut ledger = FoodLedger::new(verifier.verifying_key.clone());
    let ok = ledger.credit(verifier.sign_credit(100.0, 0));
    println!(
        "[授信] 验证者签名授信 100 → 账本验签 {}",
        if ok { "通过" } else { "拒绝" }
    );

    // 1. 稳态调控 + 真反馈：目标由体感派生（亏空→吃，盈余→探索）。
    let mut c = Coupling::new(40.0);
    println!(
        "\n[稳态调控 + 真反馈] 初始能量 {:.0}（设定点 {:.0}），食物 {:.0}",
        c.soma.energy(),
        HOMEOSTATIC_SETPOINT,
        ledger.balance()
    );
    for t in 0..8 {
        let (sig, act) = c.step(&mut ledger.tap());
        println!(
            "  tick {} 效价 {:+.0} → 目标 {:?} → {:?} → 能量 {:.0}，食物 {:.0}",
            t,
            sig.valence,
            c.mind.goal(),
            act,
            c.soma.energy(),
            ledger.balance()
        );
    }

    // 2. 伪造授信被拒（agent 不得自批收入的密码学保证）。
    println!("\n[伪造授信] organism 用自己私钥伪造签名 → 账本验签拒绝：");
    let attacker = Verifier::generate();
    let forged_ok = ledger.credit(attacker.sign_credit(999.0, 0));
    println!(
        "  伪造 999 授信 → {}",
        if forged_ok { "通过(不该发生)" } else { "拒绝(正确)" }
    );

    // 3. 无免费能量：空账本 + 濒死，本能强制 Eat 但吃 0。
    println!("\n[无免费能量] 空账本（0 授信）+ 濒死（能量 20）→ 本能强制 Eat 但吃 0：");
    let mut l3 = FoodLedger::new(verifier.verifying_key.clone());
    let mut starve = Coupling::new(20.0);
    let (_, act) = starve.step(&mut l3.tap());
    println!(
        "  实际动作 {:?}，能量 {:.0}（未增），食物 0",
        act,
        starve.soma.energy()
    );

    // 4. 主动推理（System 2）：模型选动作（最小化预测误差）。
    println!("\n[主动推理] 用生成模型选动作（最小化预测误差）：");
    let mind = Mind::new(Goal::Homeostasis);
    println!(
        "  效价 -30（亏空）→ {:?}；效价 +30（盈余）→ {:?}",
        mind.act_by_inference(-30.0),
        mind.act_by_inference(30.0)
    );

    // 5. 审美塑形探索：口味决定探索强度。
    println!("\n[审美塑形探索] 口味决定探索强度（新颖 vs 风险）：");
    let adventurous = Mind::new(Goal::Homeostasis).with_aesthetics(Aesthetics::new(0.3));
    let cautious = Mind::new(Goal::Homeostasis).with_aesthetics(Aesthetics::new(2.0));
    println!(
        "  冒险者(λ=0.3) → 新颖度 {:.1}；谨慎者(λ=2) → 新颖度 {:.1}",
        adventurous.choose_explore().novelty,
        cautious.choose_explore().novelty
    );

    let _ = Action::Eat;
    let _ = Goal::Homeostasis;
}
