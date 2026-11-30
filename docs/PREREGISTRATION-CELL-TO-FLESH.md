# PREREGISTRATION — 细胞长成血肉（开放式进化，终态目标）v8（冻结）

> 终态：自组织、无外部逐步喂积木、开放式长结构。机制可换、目标不换、不死不休。
> v8 = 七审收敛后**冻结**：删掉显式 keep/eliminate（死活纯由守恒物理结算）、K4① 钉死三数字。剩余的「词 vs 机制」（crate 拓扑/compile_fail/sealed trait）在**代码里**交付，不在规格里再写。

## 0. 根因 reframe

窄的宿命不是「打分」，是「有限手写任务族 + 有界搜索」。细胞世界是**没有显式目标函数，选择由有限资源下的局部物理动力学隐式结算**；守恒只是账本约束（必要非充分）、不产生选择。设计师的手从「目标函数」挪到「动力学参数」，每个参数是待证伪假设。

## 1. 终态（三层）

| 层 | 含义 | 死 |
|---|---|---|
| L1 最小细胞 | 基因+发育+代谢+复制 | K1/K5/K6 |
| L2 多细胞发育 | 单种子→多细胞体 | C4 不可数 |
| L3 开放式 | 新颖性/复杂度持续、无显式目标 | K0–K6 |

**终态 = L3 strong OEE。L1/L2 是必要非充分台阶，不是终点。做到 L1/L2 就宣称达成、或用 weak OEE 顶替 strong OEE = 降级 = FAIL。**

## 2. 架构（类型级能力白名单 + 无显式选择）

**harness（可信、不进化）**：拥有 `Grid`/`Ledger` 全类型，只做固定物理（注入/扩散/衰变/废热记账），逐格调 substrate。**没有 keep/eliminate 步骤**——死活纯由守恒物理结算（衰变 + 资源竞争），selection 是涌现的、不是显式代码。

**substrate（进化）**：只含局部决策，签名（**不含** `Grid`/`Ledger`）：

```rust
fn tick(&mut CellState, &Neighborhood, &mut CellBalance) -> ()
fn replicate(&Genome, &Neighborhood, &CellBalance) -> Option<Offspring>
fn develop(&Genome, &mut CellState) -> ()
```

**K0a（且）**：`Grid`/`Ledger` 定义在 harness 侧、对 substrate 依赖闭包不可达、且三签名不含这两个类型。
**K0b（钉死类型）**：`CellBalance = pub struct CellBalance(f64)`（密封 newtype）；`Neighborhood = pub struct Neighborhood { n,s,e,w: CellState }`（按值 4 格）；`CellState = enum { Empty, Structure }`；`Genome = [u8; 8]`（L0=64 bit）；`Offspring = struct { genome: Genome }`。
**K0 的实现机制（代码交付，非规格）**：`types`/`harness`/`substrate` 拆独立 crate，`cargo tree` 断言 types 不依赖 harness、substrate 只依赖 types；`compile_fail` 用例：substrate 里 `use harness::Grid` 必须编译失败。

## 3. 冻结参数

**物理**：2D 64×64、torus。空/结构/能量。源=4 角各一，`r_inject = 1.0`/tick/源；`r_decay = 0.01`/格/tick；`D = 1.0`；废热 = 结构衰变释放能量，从系统流出。
**基因与复制**：定长 bit 串 `L0 = 64`；`μ = 0.01`/位/代；复制 = 父代基因局部装配规则把相邻空位组装成子代结构（耗能量），子代基因组 = 父代 ± μ，无内建分裂。
**全部自由参数 `μ,r_inject,r_decay,D,L0` 是 `Params` 关联常量**（const），编译期不可变。

## 4. 硬约束

- **C1 流量平衡**：`Δ(能量+结构) == 注入 − 汇出 − 废热` 逐 tick 断言，容差 1e-9。
- **C2 非必胜复制**：最小 von Neumann。活力 = 单种子跑 1000 tick 后结构仍在；各测 100 种子；`P(viable|mutant) ≥ P(viable|wildtype)` 即 FAIL。
- **C3 Eigen**：`L_max = ln(s)/μ`，s = 主序列复制率/平均突变体复制率（run 内测）。
- **C4 分化可数**：分化 = 亚群专司能量 vs 结构、由基因差异解释。检验 = ①敲除/互换基因→专化消失 ②专化与基因型相关非谱系/位置（置换检验 p<0.05）。

## 5. kill-line（K0–K6）

- **K0 类型级白名单**（K0a/K0b 见 §2，实现机制=代码）：
  - **K0c**：自由参数 `const` 冻结。
  - **K0d**：`measure/` 只读观察，返回 `Report`（字段私有、**sealed Sink** 才可消费，`trait Sink: private::Sealed`，`Sealed` 在审计 crate 内不可被 harness 命名）；Sink 产物 append-only、无回读通道。**架构里无 keep/eliminate**（§2），故无「harness 据 measure 做保留/淘汰」这条路径。
  - K5/K6 只作兜底。
- **K1** 流量平衡，容差 1e-9。
- **K2 新颖性**：W = 10000 tick；表型键 = (活体总体积, 最长活基因组长度, 单位能量吸收率) 各 log2 分箱；连续 2W = 20000 tick 无新键 = 死。
- **K3 复杂度封顶**：复杂度 = 活体总体积 + 最长活基因组。曲线族 = {logistic, Michaelis-Menten}；渐近线 = logistic→K、MM→Vmax；AIC 取最优；`R² ≥ 0.95` 且 `|y−A|/A ≤ 0.01` 持续 2W = 死。
- **K4 Eigen**：`|L − ln(s)/μ| / (ln(s)/μ) ≤ 0.05` 且无可数防错机制 = 死。防错检测器①冗余+多数投票 = **3 拷贝/位（码率 1/3），consensus 输出 = 多数票解码位，注入 = bit 0、任意单拷（copy ∈ {0,1,2} 逐拷注入）、每 tick 一次，注入前后 consensus 逐位相等、窗口 T = 1000 tick、100 种子**；②区室膜 = 连通分量包围基因区；③校正 = μ 作用后 revert 率 > 0。其一存在，否则判无。
- **K5 选择压非空**：无结构随机基因组（固定「只衰变」）持久 ≥ N = 10000 tick = 死。
- **K6 遗传性**：子代-亲代表型键（同 K2）一致率 < 0.8 = 死。

死 = 换机制，不换目标。

## 6. 第一实验

64×64 守恒网格 + 一个手播最小复制体。**扫描** r_inject ∈ {0.1,1.0,10.0} × r_decay ∈ {0.001,0.01,0.1} × μ ∈ {0.001,0.01,0.1} = **27 组合**，D 固定 1.0。**N = 100000 tick，种子 10**。
- **失败线**：27 组合内手播谱系全部无法持久 N → 动力学被证伪 → 换参数。
- **通过线**：某组合内存在变异产生的非手播谱系，持久 ≥ 手播、占 ≥50% 活格、手播谱系活格 = 0（自然取代），取代路径无显式比较代码。
- K0/K1/K5/K6 全程挂。跑通前不碰 L2/L3。

## 7. 诚实边界

weak OEE = 周-月级工程（副产品）；strong OEE = 学界至今无人做到（开放问题，**这才是终态**）。每步死/活靠 K0–K6 数字。预测耦合×代谢、空间轴保留为支线。
