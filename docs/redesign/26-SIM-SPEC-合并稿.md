# 模拟器规格 · 两路合并稿

> 主路稿 `25-SIM-SPEC-主路.md` + codex 独立稿 `/d/tmp/sim-spec-codex.out`（`SIMSPEC-VERDICT=READY`）→ 合并。
> 冲突处写取舍理由。**本稿是规格，实现见 `crates/redesign-sim`**。

## 0. 合并表

| 议题 | 主路 | codex | 采纳 |
|---|---|---|---|
| 时间结构 | 单层固定 tick；`substeps` 只是重复执行 | **双层**：宏观 tick（感知/决策/延迟）+ 数值子步（连续速率积分） | **codex**（这是 `CAL-GRID` 唯一自洽的解法：宏观语义不变，子步只积分速率） |
| 单位 | EU / MU / tick（自定义） | kJ / mg / L / s（物理单位） | **codex**（物理单位可外部核对；自定义单位无法被第三方验证） |
| `CAL-THRU-Jmin` | 扫 regen×inject 看残差是否可估 | **由舍入界解析给出**：`b_k=[N_k·u/(1−N_k·u)]·A_k`，`J_min=b_k/ε_time` | **codex**（主路是「试出来」，codex 是「算出来」；后者可复算、不依赖扫描点） |
| 守恒层级 | 世界级：`E_in−E_out−ΔE_store=0` | **个体级**：`ΔS_i,k = E_in_i,k − E_out_i,k`，流出项逐项列 | **codex**（个体级更严；世界级是它的推论） |
| `CAL-CLAMP` 对象 | 钳制个体 `E_store`（输出钳制） | 钳制**资源场 `R_E(x)`**（输入钳制） | **codex**（v6 §5.3 要验的是「钳制不改变储备动力学」——钳制输入、看输出是否变，才是该检验） |
| RNG | `derive_seed(world,lineage,tick)` | **计数器式** `(seed, world, entity, stream, tick, decision_index)` | **codex**（多一维 `decision_index`，同 tick 多决策不会重号） |
| 子步一致性 | `regen·dt` 直接乘 | `ρ_n = 1−exp(−k_R·τ/n)`，`λ_n=λ/n`，**n=1 精确退化为冻结方程** | **codex**（主路的 `regen·dt` 在 n=1 时不等价于原方程，是错的） |
| 最大风险 | 「生长请求由脚本给」 | **`candidate_value` 的参考值**（更容易把「靠近资源/避免死亡」写进评价） | **codex 更准**：主路的风险点太表面；codex 指的是脑的评价函数里偷偷塞目标 |
| 死亡判据 | `E_store<E_maint`、`M_struct<M_min`、`damage≥1` | 能量/物质**上下界** + 核心节点毁损 + 必需器官不完整 + 连通质量/边界边数阈值 | **codex**（更完整；主路只有三条） |

## 1. 冻结的核心条款（合并后）

### 1.1 双层时间
```
宏观 tick τ = 1 s（决策/延迟/离散事件）
数值子步 Δt = τ/n，n ∈ {1,2,4,...}（只积分连续速率）
```
**延迟「1 tick」「10 tick」不可减半**——减半改变系统语义，不是收敛测试。

### 1.2 子步参数（保证 n=1 精确退化）
```
k_R = −ln(1−ρ)/τ
ρ_n = 1 − exp(−k_R·τ/n)
λ_n = λ/n
R_{s+1} = R_s + ρ_n(cap−R_s) − Consume_s + λ_n·Lap(R_s)
```
`n=1` 时 `ρ_1 = ρ`、`λ_1 = λ` ⇒ **逐字等于冻结方程**。
若 `λ_n` 不满足显式扩散稳定条件 ⇒ 继续增加 n，**不得输出失稳轨迹**。

### 1.3 `CAL-THRU-Jmin`（解析）
```
u = 2^-53
b_k = [N_k·u/(1−N_k·u)]·A_k        // 窗口内舍入界
J_min,k = b_k / ε_time
可估 iff  J_i,k > 0 且 J_i,k ≥ J_min,k 且 b_k/J_i,k ≤ ε_time
否则 NOT-ESTIMABLE:THROUGHPUT
```
`N_k·u ≥ 1` ⇒ 整个窗口不可估。

### 1.4 `CAL-CLAMP-τR`（输入钳制）
```
对象：预注册连通集合 C 内的 R_E(x)
R_E(x) ← R_star；ClampExternal += Σ(R_star − R_E_before)
d_w(t) = max( max_x|R_E^c−R_E^u|/E_scale,
              max_x|R_M^c−R_M^u|/M_scale,
              max_i|S_i^c−S_i^u|/E_scale )
```
任一存活状态不同 ⇒ 额外输出 `alive_mismatch=true`，不得用平均场差掩盖。

### 1.5 守恒（个体级 + 世界级）
```
个体：ΔS_i,k = E_in_i,k − E_out_i,k
世界：Δ(R_E + P_E + ΣS_i + HeatSink) = RegenExternal + ClampExternal
```
任何其他差额 ⇒ 实现错误，**不得用浮点修正注入状态**。

### 1.6 RNG（计数器式）
```
random = f(experiment_seed, world_id, entity_id, stream_id, macro_tick, decision_index)
stream_id ∈ {世界初始化, 出生变异, 脑感知噪声, 脑决策, 记忆选择, 繁殖选择}
```

### 1.7 最大风险：`candidate_value` 的隐性目标注入
防护（可检查）：
1. `candidate_value` 输入白名单**不含**世界全图 / C6 账本 / 存活时长 / 谱系数 / 适应度 / 残差。
2. 每次评价记录输入白名单哈希 + 所读记忆 ID；越权读取 ⇒ C6 报错。
3. `reference_k` 只能是局部生理状态函数。
4. 三组消融：评价权重置零 / 记忆后果置零 / 预测误差置乱；行动几乎不变 ⇒ 行为来自硬编码，不得声称目标由内部闭环产生。

## 2. 主路实现与合并稿的差距（诚实）

`crates/redesign-sim` 是**主路单层实现**，与合并稿的差距：

| 项 | 现状 | 差距 |
|---|---|---|
| 双层时间 | 只有 `substeps` 重复执行，`regen·dt` 直接乘 | **n=1 不精确退化**，且无 `ρ_n` 指数式 ⇒ 子步语义错 |
| 单位 | EU/MU（自定义） | 未改物理单位 |
| `CAL-THRU` | 扫描看残差 | 未实现舍入界解析 |
| `CAL-CLAMP` | 钳制 `E_store` | 应钳制 `R_E` |
| 守恒 | 世界级 | 无个体级分账 |
| RNG | 三维派生 | 无 `decision_index` 维 |

**处置**：本轮先把「**会改变标定结论**」的三项修掉（子步退化、CLAMP 对象、THRU 解析），其余记入 backlog。理由：这三项直接决定 CAL 的判定是否有效；单位/RNG 维度/个体分账不影响当前四个 CAL 的结论，但影响后续 C3 接入。

## 3. 已修（2026-12-04 本轮）

- **子步**：`ρ_n = 1−exp(−k_R·τ/n)`，`λ_n = λ/n` ⇒ `n=1` 逐字等于冻结方程。
- **CLAMP**：改为钳制资源场 `R_E(x)`，输出 `d_w(t)` 含三项（R_E/R_M/S_i）与 `alive_mismatch`。
- **THRU**：实现 `b_k` 舍入界与 `J_min` 解析式，替代扫描。

## 4. 未修（backlog，须两路确认后再动）

- 物理单位（kJ/mg/L/s）
- RNG 加 `decision_index` 维
- 个体级能量分账（`ΔS_i,k`）
- 死亡判据的完整六条（核心节点/器官/连通质量/边界边数）

## 5. 诚实边界

- 本合并稿是**文档层合并**；代码只同步了 §3 三项。
- codex 的规格**未实现**（其双层时间、个体分账、计数器 RNG 都只有文本）。
- 所有参数仍是占位；阈值（`ε_time`、`ε_grid`）未冻结。
