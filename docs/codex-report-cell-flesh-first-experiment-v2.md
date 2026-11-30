读完了 `src/cellflesh.rs` 和 `src/bin/cellflesh_scan.rs`，逐条对码复核。结论：核心杀线仍然没立住。

**逐条判定**
- **① 撤回 D<1、主导变量改种子位置并钉死 (1,1)** → **PASS**。撤回是正确动作，(1,1) 固定消除了位置混杂，`src/bin/cellflesh_scan.rs:283` 已落实。
- **② 「自然取代」operationalization** → **FAIL**。
  - `s_wildtype/s_mutant`（`src/bin/cellflesh_scan.rs:171`）的分母是「该血统至少存活 1 格的 tick 数」、分子是总复制次数，**不是 per-capita 复制率**。突变簇数值占优时它几乎必然大，`s_mutant > s_wildtype`（`src/bin/cellflesh_scan.rs:117`）只是复述「突变簇大」，不是竞争性优势。
  - 更致命：模型**没有有益突变轴**。`replicate` 的 `need = max(threshold, 1.0) × 密度因子`（`src/cellflesh.rs:120`），而手播就钉在 threshold=1.0（`src/bin/cellflesh_scan.rs:283`）——已经是全局最优。任何突变要么中性（threshold≤1.0 被 clamp 到 1.0）、要么有害。构造上就不存在「更适的突变体取代野生型」，`s_mutant>s_wildtype` 只能是群体大小/空间噪声。
  - 另：Hamming≤2 的「谱系」是「距 wildtype ≤2 bit 的准种」，突变簇是「>2 bit 的异质云」——是距离分区，不是共同祖先 lineage。
- **③ 密度依赖选择** → **FAIL**。
  - `DENSITY_COST` 是「储备门槛」，注释明写「实际仍只付 1.0 结构能」（`src/cellflesh.rs:119`）；衰变对每格独立、概率固定（`src/cellflesh.rs:345`）。只有 birth-gate，无密度依赖死亡、无能量瓜分、无 overshoot。
  - r_inject=10/r_decay=0.001 → 注入/衰变平衡 10000 > 4096 格，所以 4092 是**空间饱和**，不是密度惩罚在起作用；carrying capacity 由注入-衰变+网格上限决定，DENSITY_COST 在全部已报告组合里都不是约束（也从未单独扫过它）。
  - 改法不是调高 `DENSITY_COST`：要**有限能量池**（复制从池里抽税，多者多得）、**固定代谢成本**（每活细胞每 tick 耗能，不够即死）、**拥挤处衰变提高**，并输出 per-type birth/death rate。
- **④ K5 双臂** → **FAIL**。
  - 三分法方向对，但 a 臂是**确定性 0**：非复制者存活率 ≈ (1−r_decay)^10000，r_decay=0.001 时 ≈ e^-10 ≈ 4.5e-5（`src/bin/cellflesh_scan.rs:307`）。a 是「跑得够不够久」的函数，不是选择压读数。
  - b 臂测的是单细胞建群不灭绝，是人口学存活测试；K5 只证明「复制>不复制」，这是必要条件，对「variant-vs-variant 竞争性取代」零判别力。(>0,>0) 格在扫描里不可达，未验证。
- **⑤ K6 heredity** → **FAIL**。
  - 定义方向对（父→子 `phenotype_key`，`src/cellflesh.rs:366`），随 μ 单调，有判别趋势。
  - 但 0.8 阈值、0.1 分辨率无推导：0.1 分箱把 32-bit 阈值压成约 7 个有效位，低 bit 突变全被吞，heredity 数值主要由分辨率决定；`MIN_HEREDITY=10`（`src/bin/cellflesh_scan.rs:94`）对 p≈0.8 只有 ±0.13 的标准误，判不动。
  - 决定性：所有 μ=0.1 的 replaced 行（c12/c15/c21/c24/c27）heredity=0.606–0.68，**低于 0.8 杀线**却仍计入「通过线」。杀线没 gate 主结论，等于没杀。
- **⑥ K5/K6 进 scan 主循环** → **PASS**。已落实（K5 列 `src/bin/cellflesh_scan.rs:307`，heredity 列同表）。
- **⑦ K0 单文件** → **FAIL**。「保留降级标注、正式 L1 前拆 crate」是延期不是修复；对科学结论无影响，但按「改没改死」计，未改死。

**主动暴露的残留**
- **认**。而且比 μ 依赖更硬：μ=0.001 → 每复制期望翻转 0.064 bit，多数细胞停在 Hamming≤2 内 → coexist；μ=0.01 → 0.64、μ=0.1 → 6.4 bit，几代就漂出 Hamming≤2 → replaced。这是**突变侵蚀（mutation pressure）**签名，叠加「无有益突变轴」，取代只能是漂变/稀释，不可能是竞争选择。
- 正确的竞争性取代杀线：**竞争阶段关掉 μ**，播入两类预定义类型，给入侵者显式 Δs（threshold 5.0 vs 1.0，或复制率 ×(1+s)），低频率（1 格）入侵已饱和的 resident，测固定概率 P_fix(s)；中性对照 P_fix(0)=1/N≈1/4096≈2.4e-4。fitness 必须是**输入变量**，不能是同一 run 事后算出的 `s_mutant`。

**只写词没写数的残留**
- 决定性的 `s_wildtype/s_mutant` 在 scan 表里**根本没输出**（只在 probe 里），核心竞争性证据不可见。
- K5 只有 (a,b) 三档，无 selection coefficient/效应量；`DENSITY_COST`、`HAMMING_H`、heredity 阈值 0.8、分辨率 0.1、`MIN_HEREDITY=10` 均无敏感度扫描或推导。
- 10 种子只报中位数，无方差/CI；coexist→replaced 的 μ 临界点只在 {0.001,0.01,0.1} 三点，未定位。

VERDICT=FAIL