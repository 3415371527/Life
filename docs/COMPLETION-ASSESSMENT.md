# 完成度自评 · 赛博智能生命体（Rust 从零重写）

> 定稿：2026-11-21。逐条把目标要求映射到**实现 + 测试证据**，并诚实标注剩余。

---

## 一、核心目标

> **会演化的代谢体 × 会思考的脑子，相互耦合**，有思想/意图/审美/本能/情绪/记忆/进化。

| 要求 | 实现 | 测试证据 |
|---|---|---|
| 会演化的代谢体 | `soma`(饿/死/本能/衰老) + `evolve`(遗传/变异/选择) | 24 条 soma/evolve 测试 |
| 会思考的脑子 | `mind`(真反馈/滞后/承诺/记忆/前瞻/审美) + `generative`(FEP) | 12 条 mind 测试 + 3 条 generative |
| 相互耦合 | `coupling`(体→脑/脑→体两通路 + 消融开关) | `closed_loop_regulates_when_both_channels_intact` 等 |

## 二、七性逐条

| 性 | 实现 | 测试 |
|---|---|---|
| 思想 | `thought`(内部内容泛化，2 通道协同+泛化) | 4 条 |
| 意图 | `mind`(目标带滞后派生 + 承诺记忆) | `hysteresis_prevents_flapping`、`commitment_resumes_after_interruption` |
| 审美 | `aesthetics`(凹效用+冲突特征) + `mind`(塑形探索下界+强度) | `aesthetic_prefers_balanced_not_naive_max`、`aesthetics_shapes_explore_choice` |
| 生物本能 | `soma`(本能不可删，下沉进 metabolize) | `instinct_enforced_inside_metabolize` |
| 情绪 | `mind`/`soma` 耦合(体感效价) | `somatic_signal_holds_valence` |
| 记忆 | `memory`(语义查询) + `mind`(拉马克继承) | `memory_modulates_behavior`、`memory_is_heritable` |
| 进化 | `evolve`(遗传/变异/共享竞争/新颖度/QD/POET) | `selection_lowers_decay`、`novelty_search_maintains_diversity`、`poet_coevolves_harder_environments` |

## 三、FEP 闭环（评审点名的"话术"→做实）

| FEP 要件 | 实现 | 测试 |
|---|---|---|
| 生成模型 | `generative::GenerativeModel`(参数化) | `model_predicts_next_valence` |
| 预测误差 | `prediction_error` | `prediction_error_decreases_with_learning` |
| 学习(变分推理) | `learn`(delta 规则) | `model_learns_dynamics_from_prediction_error` |
| 前瞻驱动目标 | `mind.perceive`(用预测效价派生) | `anticipation_acts_before_deficit` |
| 模型驱动动作 | `act_by_inference` + `use_inference` 回路 | `active_inference_path_regulates` |

## 四、安全（agent 不得自批收入）

| 层 | 实现 | 测试 |
|---|---|---|
| 能力分离 | `FoodTap` 无 credit 方法 | 编译期（无此方法） |
| 签名 | ed25519 `credit` 验签 | `forged_credit_rejected` |
| 防重放 | nonce + `used_nonces` | `replay_rejected` |
| 定点精确 | i128 千分位 | `conservation_is_exact_in_fixed_point` |

## 五、端到端

`full_organism_loop_works`：完整活体跑 200 tick，验证存活 + 记忆增长 + 目标追踪 + 模型学习。

**总计：70 测试全绿（0.86s）。**

## 六、诚实标注的剩余（可选深化，非核心）

> **2026-11-21 更新：以下 4 项已全部落实**（见 DECISIONS 第二十七步）。

1. ~~真实进程边界~~ ✅ `src/bin/verifier.rs` + `src/verifier_process.rs` + `tests/process_boundary.rs`。
2. ~~FEP 认识论价值~~ ✅ `expected_free_energy` + `act_by_free_energy`（务实+认识，好奇度平衡）。
3. ~~POET 环境 1 维~~ ✅ `Environment` 加捕食/温度（多维）。
4. ~~审美 explore_cost 未接进 metabolize~~ ✅ `Soma.explore_cost` 接进，预测与实际一致。

**当前无未落地项**。剩余的只是工程打磨（如更细的定点比例、更多维环境维度），非核心缺口。

## 七、结论

**核心目标已达成，且 4 项可选深化全部落实**：一个可编译、可测试（77 绿）、可演示、版本化的赛博智能生命体——
会演化的代谢体 × 会思考的脑子，两者耦合，七性齐备，FEP 完整闭环（务实+认识），演化四形态 + 多维 POET，
安全（签名+防重放+定点+进程边界）。
