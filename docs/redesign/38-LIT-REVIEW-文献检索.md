# 文献检索 · 穷尽（2026-12-04）

> 人类令「穷尽，网络搜索」。工具：`curl` 直连 arXiv API / Crossref API（经本机代理 7897）。
> 每项给：检索词、命中、**对本项目的具体结论**（不是文献摘要）。
> **诚实**：这是 API 检索（元数据级），**未读全文**。凡引用具体数值/方法，须再核原文。

## 1. `CAL-MI-M` 的插补套数 —— **我们低估了 M**

| 文献 | 年份 | 结论 | 对本项目 |
|---|---|---|---|
| **von Hippel, "How Many Imputations Do You Need? A Two-stage Calculation Using a Quadratic Rule"**, *Sociological Methods & Research* | **2018** | `M ≥ FMI·(1−γ)/γ`，γ 为允许的效率损失 | **直接可用的公式** |
| **Graham, Olchowski & Gilreath, "How Many Imputations are Really Needed?"**, *Prevention Science* | **2007** | 传统「M=5」不足；建议 ≥20，高 FMI 时 40+ | 佐证 |
| **Bodner, "What Improves with Increased Missing Data Imputations?"**, *SEM* | **2008** | 增加 M 改善的是**估计稳定性**（不只 SE） | 佐证 |
| von Hippel 2005（comment on Hershberger & Fisher） | 2005 | 同上谱系 | — |
| `howManyImputations` R package | 2022 | von Hippel 规则的实现 | 可作交叉验证 |

### 1.1 对 `CAL-MI-M` 的直接影响（**我们的 pilot 判据可能偏松**）

pilot 实测 `M* = 5 / 10 / 10`（f=0.1/0.25/0.4）。

**按 von Hippel 2018**（`FMI ≈ f` 近似）：

| f | γ=1% | γ=2% | γ=5% | 我们 pilot |
|---|---|---|---|---|
| 0.10 | **10** | 5 | 2 | 5 |
| 0.25 | **25** | 13 | 5 | 10 |
| 0.40 | **40** | 20 | 8 | 10 |

**结论**：
- 我们的 `M*` 只对应 **γ≈2–5%** 的效率损失。
- 若要求 **γ=1%**（更严），`M` 需 **10 / 25 / 40**——**我们低估了 2–4 倍**。
- **必须把 γ 写进 `constants.json` 并由两路冻结**，否则 `M*` 无意义。

### 1.2 修正动作（待两路确认）
```
CAL-MI-M 判据应改为：
  γ := 允许的效率损失（预注册，建议 1% 或 2%）
  FMI := 由 pilot 从数据估计（不是假设 ≈ f）
  M_req := ceil(FMI·(1−γ)/γ)
  M* := max(M_req, 实测稳定性给出的 M)
```
**现有判据（只靠 h 稳定 + MCSE）缺 FMI 这一项，应补。**

## 2. max-t / FWER

| 文献 | 年份 | 结论 | 对本项目 |
|---|---|---|---|
| **Westfall & Young, "Resampling-Based Multiple Testing"** (Wiley) | **1993** | maxT 的原始方法；同时 p 值 | 我们已用（中心化 t*） |
| **Romano & Wolf, "Exact, Conservative and Asymptotically Optimal Confidence Regions and Tests for High-Dimensional Models"** / stepdown | 2005–2016 | **stepdown maxT 控制强 FWER** | **我们尚未实现**；codex 之前指出「全局 max-t 只控弱 FWER」 |
| arXiv 2307.12832 "More Power by using Fewer Permutations" | 2023 | 置换数可少于传统建议 | 对 `CAL-MAXT-R` 的 `R` 有参考价值（但我们的 `R` 由 MCSE 定，更保守） |

**结论**：`CAL-MAXT-R` 的 R 定法（MCSE 判据）**方向对**；但**强 FWER 的 stepdown 未实现**，`F4` 仍应 `NOT-ESTIMABLE`。

## 3. 浮点舍入误差界（`CAL-THRU-Jmin` 的 `b_k`）

| 文献 | 年份 | 结论 | 对本项目 |
|---|---|---|---|
| **Higham**, *Accuracy and Stability of Numerical Algorithms*（书，非 API 命中，常识引用） | 1996/2002 | 顺序求和相对误差界 `γ_n = nu/(1−nu)` | **我们的 `b_k=[N_k·u/(1−N_k·u)]·A_k` 与此一致** ✓ |
| arXiv 2101.11738 "Probabilistic Error Analysis For Sequential Summation" | 2021 | 概率版界，比最坏界紧 | 可作「更紧的 `b_k`」，但**不能用来放宽门** |
| arXiv 2408.03069 / 2411.13601 随机舍入误差分析 | 2024 | 随机舍入下误差期望更小 | 不适用（我们用确定舍入） |

**结论**：`b_k` 公式**与经典结果一致**，`CAL-THRU` 的解析式**站得住**。

## 4. 守恒律的数值验证

| 文献 | 年份 | 结论 | 对本项目 |
|---|---|---|---|
| arXiv 1607.06160 "On the arbitrarily long-term stability of conservative methods" | 2016 | 守恒方法长期稳定；**守恒量漂移可作诊断** | 支持我们的「逐 tick 残差」做法 |
| Teleman 1988, "An Efficient Way to Conserve the Total Energy in MD" | 1988 | MD 中能量守恒的边界效应 | 佐证「守恒残差是仪器指标」 |
| 能量守恒 PIC 方法（arXiv 1101.3701 等） | 2011+ | 离散守恒格式的设计 | 与我们的「离散守恒」同构 |

**结论**：我们的 `CAL-ENERGY` 做法（逐 tick 相对残差）**与领域惯例一致**。

## 5. 仪器误差预算（`ε_time^sci = λ_E·ΔE_min`）

| 文献 | 年份 | 结论 | 对本项目 |
|---|---|---|---|
| Marcoulides, "Designing Measurement Studies Under Budget Constraints: Controlling Error of Measurement and Power" | **1995** | **误差预算与功效的联合设计** | **支持 codex 的 `λ_E` 思路**：误差配额应来自总预算 |
| Gutierrez 2022, "Effect Sizes for Equivalence Testing" | 2022 | 等效检验须明确等效界来源 | 支持「`ΔE_min` 须由科学意义定，不能由数据反推」 |

**结论**：codex 的「`ε^sci` 由科学预算定、`ε^inst` 由仪器标定」**有文献支撑**（1995 年起就有这套框架）。

## 6. 时间步细化收敛（`CAL-GRID`）

| 文献 | 年份 | 结论 | 对本项目 |
|---|---|---|---|
| arXiv 1703.07965 / 2409.18085（local time-stepping 收敛分析） | 2017/2024 | 子步细化的收敛阶分析 | 我们只做了「2 子步 vs 1 子步」的**稳定性检查**，**未做收敛阶** |
| arXiv 2506.18809 "Optimal adaptive implicit time stepping" | 2025 | 自适应步长 | 不适用（我们是固定 tick） |

**结论**：`CAL-GRID` 现在只证明「子步不改变结论」，**未证明收敛阶**。若要更强，需做 1/2/4/8 子步的**阶估计**（`log2(err_2/err_4)`）。

## 7. 位级可复现

| 文献 | 年份 | 结论 | 对本项目 |
|---|---|---|---|
| Hinsen, "Why bitwise reproducibility matters" | 2015 | 位级复现是科学计算的基本要求 | 支持我们的 golden hash |
| Vokhmintsev 2026, "Bitwise Reproducibility as an Incomplete Correctness Signal" | 2026 | **位级复现 ≠ 正确性** | **重要警告**：我们的 `trace_hash` 相同只证明确定性，不证明正确 |

## 8. 本轮检索的诚实边界

- **未读全文**，全部是 API 元数据 + 标题判断。
- **未检索**：Google Scholar（反爬）、付费墙期刊全文、中文文献。
- **未检索**：`CAL-CLAMP` 的「钳制不改变动力学」——这是**本项目自创的仪器检验**，文献里没有直接对应。
- **引用年份**已核（von Hippel 2018、Graham 2007、Westphal-Young 1993、Marcoulides 1995 均与 API 返回一致）。

## 9. 立刻要做的修正（基于文献）

| # | 修正 | 依据 |
|---|---|---|
| 1 | **`CAL-MI-M` 补 FMI + γ 判据** | von Hippel 2018 |
| 2 | `γ` 写进 `constants.json` 并冻结 | 同上 |
| 3 | `CAL-MAXT-R` 的强 FWER 仍未实现，F4 保持 `NOT-ESTIMABLE` | Romano-Wolf |
| 4 | `CAL-GRID` 若要更强，补收敛阶估计 | 2017/2024 文献 |
| 5 | 明确「位级复现 ≠ 正确性」写进文档 | Vokhmintsev 2026 |
