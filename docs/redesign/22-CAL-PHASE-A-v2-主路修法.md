# 标定阶段协议 v2 · 主路修法（回应 codex CAL-VERDICT=FAIL 七条）

> 输入：`18-CAL-PHASE-A-主路.md`（v1）+ `/d/tmp/cal-review.out`（codex FAIL，7 条）。
> 按 AGENTS.md T0 2「FAIL 时两路各给修法再合并」，本稿 = 主路修法。**codex 独立修法已拿到**（`/d/tmp/cal-fix-codex.out` 29.9KB 详版 + `cal-fix-codex2.out` 7.0KB 简版，均 `FIX-VERDICT=READY`），已合并为 `23-CAL-PHASE-A-v3-合并稿.md`。
> **本稿先做一件必须做的事：撤回旧 pilot 的 PILOT-STABLE 标签。**

## 0. 先承认一个真实的 LEAK-01 实例

`19-CAL-PILOT-RESULT.md` 报了 MI-M `PILOT-STABLE`，但 M* 判据是在**看过 pilot 结果之后**（f≥0.25 无 M*）才从「ν 稳定」改成「MCSE」。codex 第 3、6 条指出：**这就是数据驱动改判据**，同批结果不能再称 STABLE。

**处置**：
- 旧 pilot 的全部结果降级为 **`DIAGNOSTIC-ONLY`**（只证明脚本能跑、能复现），**不得**支持任何冻结值或「稳定」结论。
- `19-CAL-PILOT-RESULT.md` 顶部已加作废标记。
- 新判据（§2）必须用**全新 pilot 世界**重跑；官方标定再用另一批全新世界。

这是本轮最诚实的部分：我们自己的流程先违反了自己写的 LEAK-01，被抓到了。

## 1. 第 1 条（仪器 CAL 状态集）— 采纳，BLOCKING 修

`§5 产物格式` 的 status 从 `FROZEN|NOT-ESTIMABLE` 扩为四态：

| status | 含义 | 前置 |
|---|---|---|
| `FROZEN` | 已标定并冻结 | 官方标定完成 + 哈希登记 + V 段复现通过 |
| `NOT-ESTIMABLE` | 标定做了，但**科学上不可估**（低功效、无合格窗） | 官方标定做了并失败 |
| `BLOCKED` | **未开始**：前置仪器/方法不存在 | 写明阻塞原因与解锁条件 |
| `PENDING-DESIGN` | 程序本身未闭合（BND-COV 操作化） | 写明缺什么 |

**不得**把「未实现」报成 `NOT-ESTIMABLE`。

## 2. 第 3 条（MI-M 判据）— 采纳，重写为 v3

### 2.1 判据（运行前写死，pilot 与官方同一程序）
对每个缺失率 f，网格 `M ∈ {2,3,5,10,20,50,100}`，**独立参照 `R_ref = 200`**：

1. **收敛**：`max_{M'∈grid, M'≥M} |h(M) − h(M')| / h(M') ≤ 5%` **且** `|h(M) − h(R_ref)|/h(R_ref) ≤ 5%`。
2. **估计噪声**：`N_REP=50` 次独立重复（同 DGP、不同插补流）估 `SE[h(M)]`；要求 `SE[h(M*)]/h(M*) ≤ 10%`。
3. **覆盖率**：`M*` 下实测覆盖率 `≥ 1−α − 2·SE_cov`（二项 MC 误差；官方标定要求 coverN ≥ 400）。
4. **参照距离**：`M* ≥ 5` 且 `R_ref − M* ≥ 50`。
5. **尾部（新增，回应 codex）**：报告 `ν(M*)` 与 `ν(R_ref)`；若 `ν(M*) < 30`，须额外报 t 分位敏感性（df 小时的区间加宽量）。**不通过 ⇒ 该 M* 不可用于需要 df 临界值的推断。**

`M*` = 满足 1–5 的最小 M；无则 `NOT-ESTIMABLE`（该 f 下 imp 不可估）。

### 2.2 容差依据（回应「未论证」）
- 5%：目标覆盖率误差 ≤1% 时，h 的相对误差 5% 在 95% 区间上约贡献 `0.05·1.96·SE ≈ 0.1·SE`，可接受。
- 10%：估计噪声不超过半宽的 1/10。
- 这两个数字**写进协议时附上述推导**；若推导被评审推翻，须重定。

## 3. 第 4 条（MAXT-R）— 采纳，三处修

### 3.1 功效门移出 R 可识别性
- **删除**「power(Rref) < 0.80 ⇒ R NOT-ESTIMABLE」。
- 低功效场景（C=8, δ=0.5）标 **`DESIGN-UNDERPOWERED`**（设计层结论），**不**并入 R 标定结论。
- R 标定只在**已确认有功效的场景**（C=16, δ=1.0）上做。

### 3.2 R* 用独立参照链
- 参照不再是 `R = Rmax` 自身（自比恒为零 ⇒ 伪稳定）。
- 用**独立随机流**的 `R_ref = 5000`（或 5 个独立 `R=2000` 的平均分位）。
- 判据：`|q_{1−α}(R) − q_{1−α}(R_ref)| ≤ max(0.01, 0.1·SE_ref)` 且 `|FWER(R) − FWER(R_ref)| ≤ 0.01` 且 `|power(R) − power(R_ref)| ≤ 0.02`。
- 另报**关键调整后 p 值在 α 附近的 MCSE** ≤ 0.01。

### 3.3 与 FWER 的关系写死
`CAL-MAXT-R` **只能使用 `CAL-FWER-α` 已冻结的家族结构与方法**；不得在标定 R 时另选控制方法。顺序：先冻结 FWER 程序，再标 R。

### 3.4 bootstrap 退化规则
- 某次 bootstrap 抽到 <2 个不同簇 ⇒ 作废并重抽，记录作废次数；作废率 >5% ⇒ 该族 `NOT-ESTIMABLE`。

## 4. 第 5 条（BND-COV）— 采纳，先冻结三件

1. **estimand 与真值泛函**（总体锐界，DGP 解析）：
   ```
   L_w^θ = [μ_1(1−f_w1) + z^L·f_w1] − [μ_0(1−f_w0) + z^U·f_w0]
   U_w^θ = [μ_1(1−f_w1) + z^U·f_w1] − [μ_0(1−f_w0) + z^L·f_w0]
   ```
   由总体参数决定，不含样本噪声。
2. **bound 映射**：`(a_w,b_w)` 由样本估计；目标 = `P_θ(a_w(X) ≤ L_w^θ ∧ U_w^θ ≤ b_w(X)) ≥ 1−α`；**估计噪声进入覆盖事件**。
3. **联合性**：同时覆盖 `L` 与 `U`（联合学生化 bootstrap），检查 `a_w ≤ b_w`；跨世界同时覆盖留 `PENDING-DESIGN`。

未完成 1–3 ⇒ `PENDING-DESIGN`，**不得**报 `NOT-ESTIMABLE`。

## 5. 第 6 条（pilot/官方分离）— 采纳，三条硬规则

1. **任何 pilot 后修改** ⇒ 该 pilot 全部作废，从**全新 pilot 世界**重跑。
2. **官方 C 世界与所有开发/pilot/调参世界隔离**：登记册记 **世界生成流（seed + 参数）、派生关系、访问历史**，不只是编号。
3. **E 世界被查看或用于修规则** ⇒ 记 `CONTAMINATION-EVENT`，该批作废换新批次。

## 6. 第 7 条（遗漏）— 采纳，补五项

| 缺口 | 修法 |
|---|---|
| `EQUIV-Θ` 无程序 | 科学意义差值 `δ_sci` 由「最高目标所需最小可观测组织变化」定义，**揭盲前**两路共同冻结并写明来源；映射 `θ_− = −max(δ_sci, res)`。给不出 ⇒ `NOT-ESTIMABLE`（设计输入缺失） |
| BND-COV 未标 | 已改 `PENDING-DESIGN`（§4） |
| V 段无独立验证门 | 官方 C 标定冻结后，必须在 **V 段**独立复现冻结值（同一程序、新世界），偏差超容差 ⇒ 该 CAL `NOT-ESTIMABLE`，回 C 段重标 |
| 段检查覆盖不全 | `seg.mjs --check` 扩为**每次访问前后**都跑，覆盖开发/pilot/V/E 四类；E 段访问须单独登记 |
| 失败重标定无留痕 | 每次失败重标定新建 `cal/data/<cal>-attempt-<n>.json`，旧文件保留；同一 CAL 连续 3 次失败 ⇒ 停，送两路评审 |
| 哈希清单不全 | 产物加 `scenario_config_sha256`、`reference_impl_sha256`、`rng_sha256`、`worlds_manifest_sha256`、`parallel_determinism_proof` |

## 7. 改动后的 CAL 状态矩阵

| CAL | v1 | v2 |
|---|---|---|
| THRU / ENERGY-εtime / ENERGY-AGG / GRID / CLAMP | BLOCKED | **BLOCKED**（状态名正式化，附解锁条件） |
| MI-M | pilot 已跑 | **DIAGNOSTIC-ONLY**；判据 v3 待新 pilot |
| MAXT-R | pilot 已跑 | **DIAGNOSTIC-ONLY**；判据 v2 待新 pilot |
| FWER-α | pilot 已跑 | **DIAGNOSTIC-ONLY**；须新 pilot 重跑 |
| BND-COV | PENDING-DESIGN | **PENDING-DESIGN** |
| EQUIV-Θ | NOT-DONE | **NOT-ESTIMABLE**（设计输入缺失） |

## 8. 实现状态（诚实）

- **脚本已同步到 v3 判据**：`cal-stat.mjs` selftest **29 条全过**；`--pilot` 已用 v3 判据跑通（MI 三档 M*=5/10/10，覆盖率 0.925/1/1；MAXT 设计场景 **R*=10000**，低功效场景 `PILOT-STABLE-DESIGN-UNDERPOWERED`）；两次运行 `content_sha256` 逐位相同。**注意**：v2 稿里的「MAXT R*=100」是 v1 口径的旧数字，已被 `23` §1.3 的 MCSE 判据推翻。
- **但这些仍是 DIAGNOSTIC-ONLY**：按 §5.1，判据改动后旧 pilot 作废，须从全新 pilot 世界重跑才可称「pilot 稳定」。
- 本稿是主路修法；**已与 codex 独立修法合并为 `23-CAL-PHASE-A-v3-合并稿.md`**（codex 修法见 `/d/tmp/cal-fix-codex.out`，`FIX-VERDICT=READY`）。合并稿未再送第三轮评审。
- 仪器类 CAL 仍阻塞在模拟器未实现。
