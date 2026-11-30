**决定性证据（先于逐条）**

我直接跑了仓库里已编译的 `cellflesh_scan.exe`（`probe 10 0.001 0.01 1.0 20000`，种子固定 42、近源 (1,1)），结果与 findings 的对照表对不上：

- `D=1.0`：`living=4092, mutant=4092, heredity=0.969, repl=83652`
- `D=0.5`：`living=4089, heredity=0.969, repl=81974`
- `D=0.1`：`living=2049, heredity=0.969, repl=39261`

`docs/cellflesh-first-experiment-findings.md:88` 把「D=0.1」标成 `4092/83652`——这其实是 `D=1.0` 的数字；真实 `D=0.1`（2049/39261）被丢掉了。也就是说「D<1 让复制次数从 ~3 飙到 ~8 万」的核心证据是**贴错行**的，且「~3」在现行代码里没有可复现来源（probe 硬编码近源，`D=1.0` 就是 83652）。这条直接否决换参数方案的 soundness。

**一、诊断**

- ①「keep=0 ⇒ 细胞不保留能量，持久靠全局潮涨」：**PASS**。`src/cellflesh.rs:252-261` 的 `keep=1-D` 在 D=1.0 时自格被 4 邻居均值完全替换，中心种子的持久确由「总能量线性累积 → 均值过阈值」驱动，`1/r_decay ≳ 1024/r_inject` 推导成立。注意措辞：仍是「全局线性 ramp + 有界空间泊松剖面」，不是字面意义的完全均匀。
- ②「D=1.0 超 CFL 上限 4 倍」：**FAIL**。该离散化等价于标准显式 Euler 且 `λ_eff = D/4`，稳定性界是 `λ_eff ≤ 1/4 ⟺ D ≤ 1`。D=1.0 恰好在边界（checkerboard 特征值 −1，边际稳定），不是「超 4 倍」。D=1.0 不是数值上的「错」，而是稳定区边界上的**极端参数（纯 conduit）**。
- ③「D<1 是充分条件」：**FAIL**。对照实验同时改了 D 和种子位置（中心→近源），是混淆变量；且上表证明近源 D=1.0 反而满格、D=0.1 只半格。既非充分、也未必必要。
- ④「通过线 6 组合判定」：**FAIL**。`src/bin/cellflesh_scan.rs:108-113` 的「突变持久≥手播」用**累计 cell-tick 数**（`mutant_ticks_alive ≥ handseeded_ticks_alive`），是「种群×时间积分」而非持续时长；且底层 `handseeded == 精确 wildtype` 是漂变吸收态。判定口径错。

**二、换参数方案**

- ① D<1 vs 改离散化：**FAIL**。实测 D=1.0 近源即可满格 83652 次复制，D<1 不是正解，改离散化也无必要；正解是钉种子/消除位置依赖。
- ② 种子位置：钉**近源 (1,1) 或源邻格**，因为中心 (32,32) 是 keep=0 泊松剖面的能量最低点、位置决定性最强。但根上应消除位置依赖，而不是只换一个位置。
- ③ 4 角注入 + 强梯度：第一实验**换均匀注入（或多源覆盖）**；「空间生态位」按 v8 §7 留作支线，不应在第一实验混入。

**三、「自然取代」operationalization**

- ① 是否平凡化：**PASS**。`count_lineages`（`src/bin/cellflesh_scan.rs:174-185`）按 `g.bits()==wild.bits()` 精确判手播，μ>0 下精确 wildtype 是单向下沉的吸收态（μ=0.01 每代 0.64 位、μ=0.001 也有 6.2% 子代逃离），「活格=0」必到，纯漂变。
- ② 重定义：**FAIL**。应按 Hamming/quasispecies 聚类，且要求取代簇 `s_mutant > s_wildtype`（run 内实测复制率差），再加「突变簇从不可检出升到 ≥50% 且 wildtype 簇归零」的时间线，才有竞争性意义。
- ③ 密度依赖选择：根因**一半是 metric、一半是动力学**。模型其实已有对成本地板的选择（阈值→1.0），但饱和后被中性化。该加，最省 = `replicate` 内用 `Neighborhood`（已可见 4 邻格态）把成本随局部密度增——不破坏 K0b，一行量级。

**四、残留「词 vs 数」**

- ① K5：**FAIL**。`k5_no_replication_selects`（`src/cellflesh.rs:413`）只等价于断言 `r_decay>0`，恒真。应改为**双臂对比**：非复制者 vs wildtype 复制者各 100 种子，要求非复制者 N 内全灭且复制者存活率 ≥ 某阈值，输出 survival-ratio 数字。
- ② K6：**FAIL**。`src/cellflesh.rs:377-381` 与 `src/bin/cellflesh_scan.rs:154-157` 在无复制事件时回填 1.0。应改为：`heredity_total==0 → unevaluable`，K6 只在 `heredity_total ≥ 下限` 时才判；且 `phenotype_key` 的 log2 分箱在成本地板处退化（`src/cellflesh.rs:326`），要加密键分辨率。另：K5/K6 目前只在 `#[cfg(test)]` 里，scan 主循环**根本没有强制**它们，「全程挂 K0/K1/K5/K6」不成立。
- ③ K0：**PASS（带降级标注）**。第一实验可以单文件先跑（目的是证伪动力学），但必须写明 K0a/compile_fail 是「约定级、未编译器强制」；正式 L1 前必须拆 `types/harness/substrate` 三 crate + compile_fail 才算 K0 通过。

VERDICT=FAIL