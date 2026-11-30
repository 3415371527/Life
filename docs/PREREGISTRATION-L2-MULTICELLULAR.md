# PREREGISTRATION — L2 多细胞发育（单种子→多细胞体）v4

> 终态三层（v8 §1）：L2 多细胞发育 = 单种子→多细胞体，死 = C4 分化可数。
> L1 已收口（基因+代谢+复制）。本 v4 按 codex 三审裁决重写：**机制已 PASS（A/B/C 机制），本轮只修 rigor**——改口径、钉死能量模型、消除 μ=0 与区间语言的矛盾、补所有数字、锁 byte7。冻结前送 codex 四审。

## 0. v4 对三审 FAIL 的逐条修正

| 三审 FAIL | v4 修正 |
|---|---|
| C：「与谱系无关」与机制打架 | 承认**类型 = 谱系驱动的发育状态**（child_type = table[parent_type]）；「可达类型集由 byte6 决定」；**真实 K 由 byte6+byte7+子代能量=0 共同决定**（本实验 byte7=0、子代能量=0 → K=2）。删「非谱系/位置固有」 |
| C：旗舰表 0→1→2→3 = 代际深度重编码 | 诚实定性：这是**发育阶段分化**（谱系驱动，类型=发育状态），非位置指定；非单调表 G_alt 证明类型 ≠ 代际编号 |
| D：K∈{2,3,4} 无来源 + 与 μ=0 冲突 | μ=0/R_DECAY=0/D=0 下**全确定**，K 是定值非区间。断言 K=2（G_diff）/ K=1（G_ko） |
| D：主张 4 类型、判据只 ≥2 | 主张=K=2、判据=K=2；「4 类型」是**枚举容量**，由 differentiate 单元测试全 4 条目验证，不作仿真主张 |
| D：子代能量/代谢/死亡/稳定判据全缺 | 钉死全部：种子能量 1.0、阈值 0.1、成本 0.1、代谢 0、R_DECAY=0、μ=0、D=0、无注入、4 tick、**子代能量=0（L1 规则不变）** |
| D：4 方向子实验 setup 未定义 | 用「种子 4 tick 分 4 子代 → 自然落 n/s/e/w 四方向」作实证（见检验③） |
| D：检验③ 在 μ=0 下恒真 | 撤销「非随机」主张；明说**确定 by construction**，B 次复跑只作 sanity check |
| D：byte7 未锁定 | 所有测试基因组 **byte7=0（种子=Type0）** 显式锁定；byte7 是后续扩展点 |

## 1. 目标

一个基因组（单个种子）长成 **≥2 种可区分细胞类型**的多细胞体；分化由基因（byte6 分化表）驱动、可敲除、位置无关。

## 2. 设计

### A. CellState（5 变体 = 4 细胞类型 + 1 空）

```rust
pub enum CellState { Empty, Type0, Type1, Type2, Type3 }
```

- **4 细胞类型**（Type0–3）+ **1 空**（Empty）= 5 枚举变体。措辞统一：「4 细胞类型」非「4 变体」。
- 「可区分」= 不同枚举变体，本层唯一表型观测。
- **功能差异在本层 = 0**：4 类型代谢/复制行为完全相同。功能性分化（类型带不同行为）是后续 L2；本实验只证「可数类型」。

### B. 基因组字节分配

| 字节 | 内容 |
|---|---|
| 0–3 | 复制阈值（L1 不变）|
| 4 bit0 | 复制标志（L1 不变）|
| 5 | 代谢率（L1 不变）|
| **6** | **分化表**：4 条目 × 2bit = `child_type[parent_type]`，条目 i 占 bit[2i..2i+1] |
| **7** | **种子初始类型**（bit0–1，2bit → Type0..3）+ 保留 bit2–7 |

分化表 = 类型转移函数（4 态确定性自动机）。**测试基因组全锁 byte7=0（种子=Type0）**。

测试三基因组（byte6 逐位验算 + **完整 8 字节字面量**；阈值 ≈0.1 字面 `[0x02,0x8F,0x5C,0x29]`、复制标志 `0x01`、代谢 `0x00`）：
- `G_diff = [0x02,0x8F,0x5C,0x29,0x01,0x00,0xF9,0x00]`：`0→1, 1→2, 2→3, 3→3`（线性级联，示例）
- `G_ko  = [0x02,0x8F,0x5C,0x29,0x01,0x00,0xE4,0x00]`：`0→0, 1→1, 2→2, 3→3`（恒等 = 敲除）
- `G_alt = [0x02,0x8F,0x5C,0x29,0x01,0x00,0xC3,0x00]`：`0→3, 1→0, 2→0, 3→3`（**非单调**，证明类型 ≠ 代际编号）

构造函数（types crate；K0c 关联常量不变，只加构造器）：
```rust
pub fn from_threshold_metabolic_diff(t: f64, metabolic: f64, diff_table: u8, seed_type: u8) -> Genome
// = from_threshold_metabolic(t, metabolic) 基础上：g[6] = diff_table; g[7] = seed_type & 0b11
```

### C. 发育机制（类型自主分化 = 谱系驱动）

```rust
pub fn develop(genome: &Genome) -> CellState {
    CellState::from_type_index(genome.0[7] & 0b11)   // 种子初始类型，本实验锁 = Type0
}

pub fn differentiate(genome: &Genome, parent: CellState) -> CellState {
    let i = parent.type_index();                     // 0..3（Empty 非法 → panic）
    let e = (genome.0[6] >> (2 * i)) & 0b11;
    CellState::from_type_index(e)                    // 纯函数：无位置/方向/Neighborhood 入参
}

pub fn replicate(parent: CellState, genome: &Genome, nb: &Neighborhood, balance: &CellBalance)
    -> Option<Offspring> {
    if !genome.can_replicate() { return None; }
    // 能量门槛 + has_empty（同 L1；occupied = 非 Empty 邻格数）
    Some(Offspring { genome: genome.clone(), state: differentiate(genome, parent) })
}
```

- `Offspring` 增 `state: CellState`；`replicate` 增 `parent: CellState`（三审「缺 state」修正）。
- **诚实定性**：类型 = 谱系驱动的发育状态（child_type = table[parent_type]），**非位置指定**身体蓝图。这是发育阶段分化（如 C. elegans 谱系），不是 morphogen 梯度；后者是后续 L2。
- 分化不进 tick；tick 对 4 类型一视同仁（代谢规则同 L1）。
- **非对称分裂**：父代类型不变，子代类型由表决定。

### D. 能量模型（钉死，全确定）

| 项 | 值 | 依据 |
|---|---|---|
| 种子能量 | 1.0 | 足够 4 次复制（4×0.1=0.4），剩 0.6 |
| 复制阈值 | ≈0.1（字面 `[0x02,0x8F,0x5C,0x29]`）| byte0–3；= REPLICATION_COST，复制门槛 ≈0.1 |
| REPLICATION_COST | 0.1 | 结构能（L1 不变）|
| 代谢率 | 0 | byte5=0，无代谢扣减、无饿死 |
| 子代初始能量 | 0 | **L1 规则不变**（子代不继承；父代只付 0.1）|
| R_DECAY | 0 | 无随机死亡 |
| μ | 0 | 无突变 |
| D | 0 | 无扩散 |
| 注入 | 0 | 无环境能量源 |
| tick 数 | 4 | 5 格身体 |
| GRID | 7 | torus，中心 (3,3) 四邻皆空 |

**确定轨迹**（种子 T0，能量 1.0，阈值 0.1）：每 tick 种子复制一次（父代 −0.1、子代能量 0、子代因能量 0 永不复制），4 tick 后身体 = 种子 + 4 子代 = 5 格。**全确定**（μ=0、R_DECAY=0、D=0，mutate 无效果、无 rng 影响轨迹）。

### E. C4 杀线（三检验，全数字、全确定）

**可观测**：最终身体类型集 S 与类型数 K=|S|。同质 blob 数字定义 = K=1。

**检验①（分化表完整 — differentiate 单元测试，纯函数无仿真）**：
- `differentiate(G_diff, T0..T3) = [T1, T2, T3, T3]`（4 条目全验）
- `differentiate(G_ko, Ti) = Ti`（恒等，无分化）
- `differentiate(G_alt, T0) = T3`、`differentiate(G_alt, T1) = T0`（非单调，entry0+entry1）
- 数字：10 断言全 true。

**检验②（敲除 → K 降为 1 — 仿真）**：
- 4 tick 后：G_diff → 5 格 K=2（{T0,T1}）；G_ko → 5 格 K=1（{T0}）。
- 数字：K(G_diff)=2 > K(G_ko)=1（**定值**，非区间）。

**检验③（基因型决定类型 + 位置无关 — 仿真）**：
- 位置无关：G_diff 的 T0 在 4 tick 把 4 子代依次放 n/s/e/w 四方向（first_empty 顺序），**4 子代类型全 = T1**（entry0）。
- 基因型决定：同一 T0，G_diff→T1、G_alt→T3、G_ko→T0。
- 数字：4/4 方向同型；三基因组子代类型互异。

**判定**：检验① 10 断言全 true、②K=2>1、③4/4 同型 + 三基因组互异 → C4 通过。

## 3. 最小可测第一实验

种子 T0（中心 (3,3)、能量 1.0）× 三基因组（G_diff/G_ko/G_alt）× 4 tick → 5 格身体，跑 C4 三检验。全确定，单次运行即可；B 次复跑仅 sanity check（防隐藏非确定）。

## 4. 诚实边界（明说）

1. **本实验 K=2，不是 K=4**：子代能量=0（L1 规则不变）→ 只有种子复制 → 只触发 entry0（T0→子代），身体 {T0, entry0}。**4 条目完整程序由检验①（单元测试）验证，不由仿真**。
2. **K=4 级联（T0→T1→T2→T3）是后续实验**，需子代能量规则（子代继承父代能量或注入），该规则本身需 codex 另审（源头保护）。
3. **标签分化**（功能差异=0）；**谱系驱动**（非位置指定）。功能性与位置指定都是后续 L2。
4. **代码同步待实施**：CellState 5 变体、Offspring.state、replicate 加 parent、differentiate/develop 落地、harness `== Structure` 改 `非 Empty`、`from_threshold_metabolic_diff` 构造函数——在 codex 冻结 v4 后实施。

## 5. 送审问题（codex 四审）

1. A：4 细胞类型 + 功能差异=0 边界，作为第一实验自洽吗？
2. B：byte6 分化表 + byte7 锁 0，编码闭合吗？
3. C：「类型=谱系驱动的发育状态（非位置指定）」的诚实定性成立吗？C4② 自相矛盾消除干净了吗？
4. D：能量模型钉死后，三检验的数字（K=2 vs 1、4/4 同型、10 断言）可操作、无「只写词没写数」了吗？「K=2 非 K=4」的诚实边界成立吗？

VERDICT=
