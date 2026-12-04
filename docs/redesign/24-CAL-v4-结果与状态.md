# 标定阶段 v4 · 结果与状态（2026-12-04）

> 人类令：「提高 R_MAX，继续按项目修改或者推进攻克落实」。
> 本文件记录 v4 的**实际运行结果**（不是计划）。所有产物在 `cal/data/`，每份带 `content_sha256`。

## 1. 三个统计 CAL 的最终状态

| CAL | 状态 | 关键数 | 脚本 | 复现命令 |
|---|---|---|---|---|
| `CAL-MI-M` | **PILOT-STABLE**（M*=16） | 16 流 × 400 世界/f × 3 f；同时 99% CI；δ_cov=0.02 | `cal-mi.mjs` | `node docs/redesign/cal/cal-mi.mjs --run` |
| `CAL-MAXT-R` | **PILOT-STABLE**（R*=1,260,631） | 200 sim × 3 bootstrap 流 × R=1.26e6；并行 15 workers；63s | `cal-maxt.mjs` | `node docs/redesign/cal/cal-maxt.mjs --run` |
| `CAL-FWER-α` | **PILOT-STABLE** | 40 世界 × N=2e6；max U=0.0498 ≤ α；部分 null 检出 1.0 | `cal-fwer.mjs` | `node docs/redesign/cal/cal-fwer.mjs --run` |

全部仍标 **PILOT**（协议未两路终审），但三个门现在**都过了**，且是取严后的判据。

## 2. 每个门怎么从 NOT-ESTIMABLE 变成 STABLE 的（诚实记录）

### `CAL-MAXT-R`
- **v3**：`ε_p=0.01` ⇒ R≥9604；实测 R*=10000。**这是主路自定值**。
- **v3.5**：按 AGENTS 2f 取严 `δ_MC=0.0005` ⇒ `R_MIN = max(360001, 1260631) = 1,260,631`。
- **v4**：人类令提高 R_MAX 到 3e6；把 `maxtBoot` 扁平化提速 10×（50000 次 344ms → 34ms），加 worker_threads 并行（15 核）。
- **实测**：R=1,260,631，200 sim，63 秒。尾部 99% CI `[0.049964, 0.050035]` ⊆ `[0.0495, 0.0505]` ✓；p 值 MCSE `√(0.25/1.26e6)=0.000445 ≤ 0.0005` ✓；FWER 0.04 ✓；退化率 0 ✓。

### `CAL-MI-M`
- **v3**：判据「CI 下界 ≥ 1−α」。
- **发现判据不可达**（这是本轮最重要的发现）：真覆盖率恰为 0.95 时，要求 CI 下界 ≥ 0.95 的通过概率约 50%；同时 99% 区间下只剩 **0.5%**。
- **送 codex 裁定**（`/d/tmp/mi-margin.out`，`MI-MARGIN=INFEASIBLE`）：codex 确认不可达，给出替代判据「非劣性：`L_99(p̂) ≥ 1−α−δ_cov`」，建议 δ_cov=0.02 起步。
- **v4**：采纳 `δ_cov=0.02` ⇒ `coverFloor=0.93`；世界数从 40 提到 400/f（否则同时 99% 区间 ±2.6%，无法分辨 0.93）。
- **实测**：M*=16。f=0.1/0.25/0.4 在 M=16 时覆盖率区间分别 `[0.934,0.961] / [0.938,0.961] / [0.934,0.952]`，下界均 ≥ 0.93 ✓；h 相对宽度 `[0.003,0.005] / [0.008,0.014] / [0.017,0.025]` ⊆ ±0.05 ✓。

### `CAL-FWER-α`
- **v3**：N=2000/世界 ⇒ max U=0.071 > 0.05 ⇒ **NOT-ESTIMABLE**（正确：分辨率不足）。
- **v4**：N 提到 2e6/世界（codex 要求 N≥90，实测 90 时 x=5 就 U=0.065，分辨率不够）。
- **实测**：40 世界 max U=0.0498 ≤ 0.05 ✓；部分零假设（第一族真效应）检出 1.0 ✓。

## 3. 常量台账（AGENTS 2f/2g）

`constants.json` **17 条，0 个 PENDING-ARBITRATION**，`check-constants.mjs` 与代码逐一对账 PASS，变异测试有效。

其中 **2 条如实标 `CHOSEN-WITHIN-CODEX-CONSTRAINT`**（主路在 codex 约束内自选，非两路一致）：
- `CAL-MI-M.REF_M=128`：codex 只要求 2^j 序列，未给 M0/J。
- `CAL-FWER-α.NSIM=2e6`：codex 只要求 N≥90，实测需更大。

这是 2f 的正确用法：**自选要标明，不能署成两路一致**。

## 4. 还没做的（NOT-DONE）

| 项 | 原因 |
|---|---|
| 仪器类 CAL（THRU/ENERGY/GRID/CLAMP） | **BLOCKED**：重设计 C1–C6 模拟器未实现 |
| `CAL-BND-COV` | **PENDING-DESIGN**：总体/样本锐界 + 原始-对偶证书未实现 |
| `CAL-EQUIV-Θ` | **NOT-ESTIMABLE**：需预注册科学相关界 Θ |
| 强 FWER（Romano–Wolf / subset-pivotality） | 未实现 ⇒ 按 `23` §1.3，F4 应标 `NOT-ESTIMABLE` |
| 协议两路终审 | v4 判据未送 codex 逐条评 |
| 状态机退出码 0/20/30 | 三个新脚本已用；旧 `cal-stat.mjs` 未改 |

## 5. 可复现命令（全部）

```
node docs/redesign/cal/cal-stat.mjs   --selftest   # 37 条
node docs/redesign/cal/cal-maxt.mjs   --selftest   #  7 条
node docs/redesign/cal/cal-mi.mjs     --selftest   # 10 条
node docs/redesign/cal/cal-fwer.mjs   --selftest   #  7 条
node docs/redesign/cal/seg.mjs        --selftest   #  8 条
node docs/redesign/cal/check-constants.mjs         # PASS
node docs/redesign/cal/check-constants.mjs --mutate # MUTATE-DETECTED

node docs/redesign/cal/cal-mi.mjs   --run    # ~1.3s
node docs/redesign/cal/cal-maxt.mjs --run    # ~63s（15 workers）
node docs/redesign/cal/cal-fwer.mjs --run    # ~150s
```

确定性：三个脚本各跑两次，`content_sha256` 逐位相同（已实测）。

**门状态**：`check-constants` PASS（17 条 / 0 pending）、`seg --check` PASS（3 产物）、5 个脚本 selftest 全过。
**产物清理**：v3 判据的 3 个旧产物移入 `cal/data/_deprecated-v3/`（含 README 说明废弃原因，保留审计链）；`cal-stat.mjs` 顶部标「已废弃入口，仅作库」。

## 6. 诚实边界

- 全部数据来自**合成 DGP**（MI：正态 + MCAR；max-t：交换相关簇；FWER：独立/部分 null 的 p 值模型），不是真实模拟器数据。
- 三个 STABLE 只说明**标定程序本身**可用、判据可达、实现忠实；**不说明**实验设计有效。
- `δ_cov=0.02` 是 codex 建议的起点，**正式值仍须两路裁定**（已记台账）。
- 无任何 CAL 进 `FROZEN`（需 V 段独立复现 + 两路终审）。
