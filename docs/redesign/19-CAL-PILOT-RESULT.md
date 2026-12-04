# 标定阶段 · Pilot 结果（2026-12-04）

> **⚠️ 全部结果 `DIAGNOSTIC-ONLY`。** 协议 v1 被 codex 判 `CAL-VERDICT=FAIL`；v3 合并稿（`23`）未再评审。
> 这些数字只证明：脚本能跑、能逐位复现、判据程序在合成数据上行为正确。**不得**作为冻结值。
> 官方标定须协议 PASS 后，用**全新** C 段世界（≥C-0100）重跑。

## 1. 运行与可复现

```
node docs/redesign/cal/cal-stat.mjs --selftest   # SELFTEST PASS pass=29 fail=0
node docs/redesign/cal/cal-stat.mjs --pilot      # 约 3.3 min，产物写 cal/data/
node docs/redesign/cal/seg.mjs --check docs/redesign/cal/data/pilot-*.json  # SEG-CHECK PASS artifacts=5
```

- 产物含 `content_sha256`（只覆盖结果，不含时间戳/wall_ms）。`ε_p` 取严到 0.0005 后**已重跑两次**，逐位相同：
  `MI-M 9f42da18dbae` / `MAXT-R 9acb99d62e4a`（NOT-ESTIMABLE）/ `MAXT-R-lowpower ce1a7ea6885a`（NOT-ESTIMABLE）/ `FWER-indep f567883354f1` / `FWER-corr 9f801120d181`。
- `cal-stat.mjs` sha256 = `7ba18e41…`（见 `meta.program_sha256`）。

## 2. 结果（v3 判据）

### `CAL-MI-M` — PILOT-STABLE（诊断）
| f | M* | 与参照最大相对差 | SE/h | 覆盖率 |
|---|---|---|---|---|
| 0.10 | 5 | 1.45% | 0.24% | 0.925（n=40，floor=0.824，过） |
| 0.25 | 10 | 2.02% | 0.29% | 1.000 |
| 0.40 | 10 | 3.83% | 0.32% | 1.000 |

**未做**：尾部阈值集 `U`（`23` §1.2 第 5 条）未实现 ⇒ 严格按 v3，MI-M 还不能判 FROZEN。

### `CAL-MAXT-R` — **PILOT-NOT-ESTIMABLE**（按 AGENTS 2f 取严后）
- 设计场景（C=16, δ=1.0）：`R* = null`，`why = no-R-meets-MCSE`。网格上限 `R_MAX=100000` 仍不满足 `ε_p=0.0005` 要求的 `R ≥ 360000`。
- **两次推翻**：v1 的 `R*=100`（Rmax 自比，伪稳定）；v2/v3 早期实现的 `R*=10000`（用松值 `ε_p=0.01`，比 codex 严值松 20 倍）。
- **诚实结论**：在「`δ_MC=α/100` + CPU 单场景 + `R_MAX=1e5`」下，max-t 的 R **不可识别**。要改变只有两条路：提高 R_MAX（成本评估另做）或两路签字放宽 `δ_MC`（记 `[放宽放行]`）。
- 低功效场景（C=8, δ=0.5）：同样 `NOT-ESTIMABLE`（先撞 R 门）。
- **未做**：强 FWER（Romano–Wolf / subset-pivotality）⇒ 按 `23` §1.3，F4 应标 `NOT-ESTIMABLE`。

### `CAL-FWER-α` — PILOT-STABLE（诊断）
独立 null 0.0489 / 相关 null 0.04745，均 ≤ α+2SE。**未做**：部分 null（至少一族有真实效应）的强 FWER 检验。

## 3. 未做（NOT-DONE）

| 项 | 状态 | 原因 |
|---|---|---|
| THRU / ENERGY-εtime / ENERGY-AGG / GRID / CLAMP | **BLOCKED** | 重设计 C1–C6 模拟器未实现 |
| BND-COV | **PENDING-DESIGN** | 总体/样本锐界 + 原始-对偶证书未实现（`23` §1.5） |
| EQUIV-Θ | **NOT-ESTIMABLE（输入缺失）** | 需预注册科学相关界 Θ |
| 状态机退出码 0/1/2/3 | 未实现 | 脚本只输出 verdict 字符串 |
| 隔离机器检查（零重叠/时间戳/访问日志） | 未实现 | `seg.mjs` 只查段归属 |
| 取严后确定性复跑 | **已做** | 见 §1（两次逐位相同） |
| `constants.json` 8 个 `PENDING-ARBITRATION` 数值 | **未裁定** | `check-constants.mjs --strict` exit 1 |

## 4. 诚实边界

- 全部数字来自**合成 DGP**（MI：正态 + MCAR；max-t：交换相关簇），不是真实模拟器数据。
- v1 pilot 的 `PILOT-STABLE` 曾因「pilot 后改判据」被作废；v3 结果同样只是诊断，且 v3 协议本身未评审。
- 无任何 CAL 进 `FROZEN`。
