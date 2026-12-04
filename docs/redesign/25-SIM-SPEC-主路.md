# 模拟器规格 · 主路稿（C1–C6 可执行定义）

> 输入：`04-merge.md` §1–§3（组件、耦合通路、新组织定义，冻结）。
> 用途：为 `CAL-THRU / CAL-ENERGY / CAL-GRID / CAL-CLAMP` 提供可标定的仪器。
> **本稿是主路独立稿**；codex 独立稿另出，之后合并（AGENTS T0 2 合力设计固定流程）。

## 0. 三条硬约束（先写，因为它决定一切）

1. **逐位可复现**：同一 `(worldSeed, configHash)` ⇒ 轨迹哈希逐位相同。并行只按世界切分。
2. **无外部依赖**：只用 Rust 标准库（+ 已有 `rand`）。不用 GPU。
3. **仪器不得读个体目标**：C1 的资源更新只读资源场与已发生的消耗，不读任何脑状态。

## 1. 单位系统（冻结）

| 量 | 单位 | 说明 |
|---|---|---|
| 时间 | tick（整数） | 固定步长 Δt = 1 tick |
| 能量 | EU（energy unit） | 1 EU = 1 个「维持成本单位」；所有能量量纲统一为 EU |
| 空间 | 格（cell） | 网格 `G×G`，周期性边界（torus） |
| 质量 | MU（mass unit） | 结构组织；1 MU 结构 ↔ 1 EU 储能上限（见 §3.3） |

**换算**：`E_store_max = M_struct × κ`，`κ = 1 EU/MU`（冻结）。任何需要把质量换成能量的地方只用这个 κ。

## 2. 状态变量表

### C1 世界
| 变量 | 类型 | 单位 | 初值 |
|---|---|---|---|
| `R[x]` | `Vec<f64>` (G²) | EU/格 | `R0`（预注册常量） |
| `H[x]` | `Vec<f64>` (G²) | 无量纲 [0,1] | 0 |
| `regen, cap, D` | f64 常量 | 1/tick, EU/格, 格²/tick | 预注册 |
| `t` | u64 | tick | 0 |

### C2 身体（每个体）
| 变量 | 类型 | 单位 | 初值 |
|---|---|---|---|
| `E_store` | f64 | EU | `E_birth` |
| `M_struct` | f64 | MU | `M_birth` |
| `damage` | f64 | [0,1] | 0 |
| `tissue` | `Vec<TissueNode>` | — | 由种子展开 |
| `alive` | bool | — | true |
| `age` | u64 | tick | 0 |

`TissueNode { kind: u8, local_state: f64, mass: f64, energy_cost: f64 }`

### C3 脑（每个体）
| 变量 | 类型 | 单位 | 初值 |
|---|---|---|---|
| `h` | `[f64; H_DIM]` | 无量纲 [-1,1] | 0 |
| `goal` | `[f64; G_DIM]` | 无量纲 | 0 |
| `pred_err` | f64 | 无量纲 | 0 |
| `inbox_fast` | `VecDeque<[f64; S_DIM]>` 长度 1 | 无量纲 | 0 |
| `inbox_slow` | `VecDeque<[f64; S_DIM]>` 长度 10 | 无量纲 | 0 |
| `outbox` | `VecDeque<Action>` 长度 20 | — | 空 |

### C4 记忆（每个体）
| 变量 | 类型 | 单位 | 初值 |
|---|---|---|---|
| `traces` | `Vec<Trace>` 上限 `K_mem` | — | 空 |
| `Trace { content: [f64; C_DIM], valence: f64, strength: f64 }` | | | |
| `inherited` | `Vec<Trace>` 上限 `K_inherit` | — | 由亲代传 |

### C5 遗传—发育
| 变量 | 类型 | 单位 | 初值 |
|---|---|---|---|
| `genome` | `[u8; 32]` | — | 出生种子 |
| `lineage` | u64 | — | 父代 lineage |
| `rng_stream_id` | u64 | — | 派生自 (worldSeed, lineage, birthTick) |

### C6 账本（每世界一份，不可被个体写）
| 变量 | 类型 | 说明 |
|---|---|---|
| `E_in_total` | f64 | 累计注入 |
| `E_out_total` | f64 | 累计废热 |
| `E_store_total` | f64 | 当前全系统储能（含组织） |
| `events` | `Vec<Event>` | 追加式，只追加不改 |
| `deaths` | `Vec<DeathRecord>` | 死亡只记一次 |
| `E_in_tick[k]` | Vec<f64> | 逐 tick 注入（供 CAL-ENERGY 时间网格） |
| `E_out_tick[k]` | Vec<f64> | 逐 tick 废热 |
| `E_store_tick[k]` | Vec<f64> | 逐 tick 末储能 |

## 3. 每 tick 的更新顺序（冻结）

```
tick t:
  1. C1 世界再生与扩散（只读 R 与 consume 记录）
       R[x] += regen·(cap − R[x])
       R  ← R + D·Δt·∇²R   (torus 5-point)
  2. C2 代谢结算（每个活体，按 lineage 升序，保证确定性）
       a. 维持成本 E_maint = c_maint·M_struct + Σ tissue.energy_cost
       b. 若 E_store < E_maint ⇒ 饿死 → C6 记 death，alive=false，组织转残留
       c. 否则 E_store -= E_maint；C6.E_out += E_maint（维持成本视为废热）
       d. 摄食：E_store += min(R[loc], rate_max)；R[loc] -= 同量
       e. 修复：按 damage 与 repair_alloc 消耗 E_store
       f. 生长：若生长请求到达（延迟 20 tick），消耗 E_store 增 M_struct / 新组织
  3. C3 脑更新（每个活体）
       a. 体→脑：把 (E_store 偏差, damage, M_struct 负荷, local_R) 归一化 → inbox
       b. 延迟：fast 队列 push 当前，pop 1 tick 前；slow 队列 push，pop 10 tick 前
       c. 脑内部更新：h ← f(h, inbox_fast[0], inbox_slow[0], goal, mem_read)
       d. 输出 → outbox（延迟 1/5/20 三种队列）
  4. C4 记忆写入（事件驱动：摄食/受伤/死亡邻近）
  5. C5 繁殖检查（能量足够且空间有 ⇒ 产生后代，变异 genome，传记忆包）
  6. C6 账本结算：E_store_tick[t] = Σ(个体 E_store + M_struct·κ)；断言守恒
  7. t += 1
```

**关键**：C6 在**每 tick 末尾**结算，且**只追加**。`E_in_tick/E_out_tick/E_store_tick` 三条序列就是 `CAL-ENERGY-εtime` 的输入。

## 4. 能量守恒方程（精确）

```
E_in(t)   = Σ_{k≤t} E_in_tick[k]           // 注入（世界再生 + 外部）
E_out(t)  = Σ_{k≤t} E_out_tick[k]          // 废热（维持成本 + 未利用）
E_store(t) = Σ_i (E_store_i + M_struct_i·κ) // 当前储能（个体 + 结构）
```

守恒式：
```
E_in(t) − E_out(t) − (E_store(t) − E_store(0)) = 0    // 精确，无残差（设计上）
```
实现上因浮点求和有 ε。**残差定义（供 CAL-ENERGY）**：
```
r(t) = [E_in(t) − E_out(t) − (E_store(t) − E_store(0))] / E_throughput(t)
E_throughput(t) = E_in(t) + E_out(t)        // 预注册，>0
```
**逐时刻残差** `r_wk` 就是 `r(t_k)`，在预注册网格 `G_w` 上取。

**吞吐 J 的定义**（供 CAL-THRU）：
```
J(t) = E_throughput(t) / t      // 单位 EU/tick，平均吞吐
J_min = 能可靠估计 r 的最小吞吐（标定得出）
```

## 5. 死亡与结构破坏

- **饿死**：`E_store < E_maint` ⇒ 立即死亡（§3.2b）。
- **储能越界**：`E_store > E_store_max = M_struct·κ` ⇒ 溢出部分进废热（`E_out += 溢出`），**不死亡**（越界不杀，只浪费）。
- **结构破坏**：`M_struct < M_min` 或 `damage ≥ 1` ⇒ 死亡。
- **死亡迁移**：`alive=false`，`E_store` 全部进废热（`E_out`），`M_struct` 转残留（`tissue` 保留在 C1 作为残留物，可被摄食但不再代谢）。

## 6. 两条耦合通路（形式化）

### 6.1 体→脑
```
s_t = [ (E_store − E_ref)/E_ref , damage , M_struct/M_ref , R[loc]/cap , pred_err ]
     ∈ R^5，每维截断到 [-1,1]，加噪声 N(0, σ_s²)
inbox_fast.push(s_t)            // 长度 1，延迟 1 tick
inbox_slow.push(s_t)            // 长度 10，延迟 10 tick
脑输入 = [inbox_fast[0]; inbox_slow[0]; h; goal]
```
**不暴露完整账本**：`s_t` 只含 5 个聚合量，不含逐个体或逐组织明细。

### 6.2 脑→体
```
脑输出 a_t ∈ R^A（A 个动作通道）
  a_t[0..3]  = 运动请求（四方向），延迟 1 tick
  a_t[4..7]  = 代谢分配（维持/修复/生长/储备），延迟 5 tick，每通道成本 c_alloc
  a_t[8..11] = 生长请求（组织类型），延迟 20 tick，成本 c_grow·|a|
```
**成本**：每个动作通道付 `c_ch · |a_t|`（EU/tick），从 `E_store` 扣，计入 `E_out`。
**约束**：脑**不能直接加能量**——所有动作只改变分配/移动/生长请求，能量只能通过摄食获得。

## 7. 确定性实现

- **RNG 派生**：`rng_world = SplitMix64(worldSeed)`；`rng_ind_i = SplitMix64(worldSeed ^ (lineage << 32) ^ birthTick)`。每个体独立流，互不消费。
- **并行边界**：只按**世界**切分（16 线程 = 16 世界并行）。世界内严格串行。
- **浮点顺序**：所有 `Σ` 必须按固定顺序（lineage 升序），不得用 `HashMap` 迭代。
- **断言**：每 tick 后 `|E_in − E_out − ΔE_store| ≤ 1e-12·max(1,|E_in|)`，违反 ⇒ panic（仪器自检）。

## 8. `CAL-GRID-Gw` 的步长减半（**这是设计缺口，必须承认**）

设计是**固定 tick 离散系统**，「步长减半」在数学上**不直接成立**——离散系统没有连续极限。

**主路给的替代（须两路确认）**：
- **不是**「Δt 减半」，而是**时间分辨率加倍**：同一世界、同一策略，在 `t = 0..T` 上以 **2× 频率**记录（每 0.5 tick 一个采样点，中间点由线性插值或子步积分给出）。
- 子步积分：把每个 tick 的更新拆成 2 个半 tick（每半 tick 的 `regen` 与 `D·∇²` 用一半系数），检验轨迹在 `t` 整数点上的**最大偏差**。
- **判据**：整数点上的轨迹偏差 ≤ 预注册容差 ⇒ 网格稳定；否则 `CAL-GRID` `NOT-ESTIMABLE`。
- **诚实**：这不是真正的「连续极限收敛」，只是「离散化误差估计」。若两路认为不够，须改用连续时间公式（那就不是本设计了）。

## 9. `CAL-CLAMP-τR` 的钳制定义

**钳制对象**：个体的 `E_store`（储能）。钳制 = 每 tick 末把 `E_store` 拉回目标值 `E_clamp`，偏差部分进废热或从储备补。

```
E_store(t+1) = E_clamp + (E_store_after_tick − E_clamp)·(1 − clamp_gain)
```
`clamp_gain ∈ [0,1]`，预注册。`d_w(t) = R_clamp(t) − R_unclamp(t)` 是配对世界的资源轨迹差。

## 10. 最大风险：哪里最容易「手植」

| 风险点 | 为什么危险 | 防法 |
|---|---|---|
| 生长请求直接由实验者脚本给 | 等于工程编排（闸一③） | 生长请求**只能**来自脑输出，且脑输出必须付成本；C6 记每个生长事件的来源 |
| 资源场被设计成「只有某策略能吃」 | 考官编排 | C1 规则不得读个体目标；资源再生与个体策略无关 |
| 记忆被写成「直接存答案」 | 标签冒充机制 | 记忆写入只依赖事件与身体后果，不写「该选什么」 |
| 死亡阈值被调成「总能活」 | 去掉生存压力 | 死亡必须由守恒结算自然发生；标定时检查死亡率非零 |

## 11. 诚实边界

- 本稿**未实现**；所有常量（`R0, cap, regen, D, c_maint, E_birth, M_birth, H_DIM, ...`）都是**占位**，须在实现后标定。
- §8 的「步长减半」是**设计缺口**，主路的替代方案未经两路确认。
- 本稿是主路独立稿，未与 codex 稿合并。

## 12. 实现状态（2026-12-04，本轮）

> **本稿已被 `26-SIM-SPEC-合并稿.md` 取代**（codex 独立规格稿已回）。合并稿修正了本稿三处错误：子步参数、CLAMP 对象、THRU 判据。以下为合并前的历史记录。

### 合并后已修（见 `26` §3）

| 项 | 主路原实现（错） | 合并后（对） |
|---|---|---|
| 子步 | `regen·dt` 直接乘 ⇒ n=1 不等于原方程 | `ρ_n=1−exp(−k_R·τ/n)`、`λ_n=λ/n` ⇒ n=1 逐字退化 |
| CLAMP | 钳制个体 `E_store`（输出） | 钳制资源场 `R_E(x)`（输入），差额记 `ClampExternal` |
| THRU | 扫 regen 看残差 | `b_k=[N_k·u/(1−N_k·u)]·A_k`、`J_min=b_k/ε_time` 解析 |

**修正后的实测**：ENERGY `6.07e-13`；GRID `6.40e-15`（substeps 1 vs 2，归一化后几乎重合 ⇒ 网格稳定）；CLAMP `max_d=0.713`（归一化，钳制输入显著改变轨迹）。测试 **13 passed**。

### 合并前的记录（保留供审计）

**已实现**：`crates/redesign-sim`（零依赖，仅 std）
- `rng.rs`：SplitMix64 + 派生种子 + 5 条测试
- `world.rs`：C1 资源场 + C2 极简代谢体 + C6 账本 + 7 条测试
- `bin/cal_instrument.rs`：四个仪器 CAL 的测量入口

**测试**：`cargo test --offline -p redesign-sim` ⇒ **12 passed, 0 failed**（含守恒逐 tick 断言、确定性轨迹哈希、饿死、子步、钳制守恒）。

**实测（grid=32, ticks=200, seed=20261215）**：
| CAL | 结果 | 判读 |
|---|---|---|
| `CAL-ENERGY-εtime` | `max_abs_r = 6.07e-13` | 守恒到双精度极限 ⇒ 残差门可设极严 |
| `CAL-THRU-Jmin` | regen 从 0 到 2e-2 扫 21 组；`max_abs_r` 均 ≤ 2.5e-10 | 残差在吞吐低至 `J≈0.038` 时仍可估 ⇒ **J_min 很低** |
| `CAL-GRID-Gw` | substeps 1 vs 2：`max_rel_dev = 1.18e-3`，轨迹哈希不同 | 子步确实改变离散化；相对偏差 0.12% ⇒ 网格稳定（阈值待定） |
| `CAL-CLAMP-τR` | `max_d = 0.271`、`mean_d = 0.269` | 钳制显著改变轨迹 ⇒ 钳制实验有可测效应 |

**产物**：`cal/data/instrument/pilot-instrument.json`（`segment=C`，`seg.mjs --check` PASS）。

**诚实边界**：
- 这是**极简仪器**，只有 C1/C2/C6；**没有脑（C3）、记忆（C4）、进化（C5）**。仪器标定只需要守恒与确定性，不需要这些。
- 数值仍是**合成 DGP**（资源场 + 单代谢体），不是真实实验数据。
- `CAL-GRID-Gw` 的「步长减半」在本实现里是 **substeps=2**（半 tick 子步），不是连续极限收敛；§8 已承认这是设计缺口。
- 阈值（`ε_time`、`J_min`、`τ_R`）**尚未冻结**——本轮只测出「可达范围」，正式冻结须两路评审。
