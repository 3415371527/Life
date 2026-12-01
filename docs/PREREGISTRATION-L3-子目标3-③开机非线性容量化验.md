# ③ 开机非线性容量化验（v5.1 预注册；杀线冻结于正式种子运行之前）

> 承接 v1 负结果与 codex 对 v1/v3/v4 的三轮 FAIL。v5 只保留**一个主判据**：同一输入、同一 seed、同一 PCA 基下，cap 参数 1.5 vs 2.0 的配对 QMC 差（H_cap）。所有「饱和」因果措辞降级：cap 是复合干预（同时改变 mean r 存储），不单独归因于饱和强度。
> 状态：**待 codex 对 v5.1 PASS 后运行正式种子 {101..108}**。pilot 种子 7 仅校准，聚合器显式排除，不计入正式判读。

## 0. codex v4 的 L1–L4 落实

- **L1（因果措辞）**：假设改名 **H_cap**——「收紧 cap 参数（复合干预）是否提高 QMC」。结论只允许「配对条件下收紧 cap 的 QMC 更高/不更高」，禁止「饱和导致/提升容量」。报告两臂 `mean_u`、`r_mean`、`r_max` 作为复合干预的工作点证据（pilot：cap2 r_mean=0.03, r_max=3.5；cap1.5 r_mean=0.41, r_max=5.0）。
- **L2（功效/检验）**：n=8（种子 101–108）。主检验 = 逐 seed 的 **Δ_debias 精确符号翻转置换检验**（2⁸=256；单侧全正 p=0.0039，7/8 正 p=0.035）。**真实拒绝域 = p<0.05，即 ≥7/8 正**；单侧配对 t 只作参照、不绑定。**预注册 MDE（按绑定符号检验）**：d=Δ/σ_Δ≈1 时功效约 63%，d≈0.6 时约 31%；t 检验的 80%/42% 仅参照。结论必须标注「条件功效」；不设「趋势/边际」第三档，未达 α=0.05 即判不支持。
- **L3（主统计量）**：`QMC = Σ_{300 对} max(R²,0)` 有正偏 floor；主统计量用**逐臂逐 seed 去偏** `QMC_debias = QMC − null_mean`（null_mean 来自该臂该 seed 的 1000 次联合置换），`Δ_debias = QMC_debias(test) − QMC_debias(ref)`。同时报同尺度比值 `(QMC−null_mean)/(shift_p99−null_mean)` 与 z。`Δ_raw` 仅 robustness。
- **L4（共享管线）**：
  - 两臂在同一进程、同一 s、同一世界 RNG seed 下运行；
  - PCA 只在参考臂（cap=2.0）train 拟合一次，两臂投影到**同一基**（禁止逐臂 PCA）；
  - 所有特征标准化的均值/方差只用参考臂 train，应用到两臂（禁止逐臂归一化）；
  - 目标对 taps 的残余化系数只拟合一次（taps 与目标两臂完全相同）；
  - 置换 null 与循环移位 null 的每个 draw **同时作用于两臂**，得到 Δ 的配对 null；
  - 全部 300 个 lag 对参与 QMC（无 top-K 挑选）；top 对仅描述；
  - 所有读出权重 train-only，R² 只在 test；PCA 累计方差（相对 trace）与 top-10 残差报告（pilot 0.950 / 5.7e-3）。

## 1. 主问题与主判据

**H_cap：收紧 cap（1.5 vs 2.0）提高 P1/P2 空间 PCA-10 的二阶记忆容量。**
- 主臂：ref = cap 2.0；test = cap 1.5；base=0.5、amp=5、p=0.1；同一 seed 同一 s。
- 主统计量：`Δ_debias(sp10)` 的 8-seed 配对符号翻转检验。
- **判定**：one-sided 符号翻转 p<0.05（即 ≥7/8 正）且 mean Δ_debias>0 ⇒ 支持 H_cap；否则不支持。配对 t 只作参照。
- 辅助（纯报告，不承重）：两臂 `QMC_sp10` 各自 vs 其 shift_p99；`Δ` 的逐 seed 配对置换 p 与 shift p；同尺度 z。

## 2. 正式 arms（8 seeds：101–108）

| 臂 | 模式 | base | amp | p | cap | 用途 |
|---|---|---|---|---|---|---|
| ref | pulse | 0.5 | 5 | 0.1 | 2.0 | 主判据参考 |
| test | pulse | 0.5 | 5 | 0.1 | 1.5 | 主判据处理 |

专用实现：`src/bin/metabolic_cap_dose.rs`（两臂同进程、共享 PCA/标准化/残余化、配对 null）。其余臂（低幅、uniform、cap off、decouple、ESN）用 `metabolic_capacity_nl.rs` 作**探索性**上下文，各自 3 seeds，明示不计入主结论。

## 3. 仪器（K0）

- 两臂 sat 差 ≥0.10（pilot 0.498 vs 0.324）；alive 漂移 <15%；PCA conv_res ≤0.05；cum@10 报告。
- `taps` QMC ≤0.005 且 Δ_taps=0（两臂同输入）；`lr` QMC ≤ max(shift_p99_lr, 0.01) 且 Δ_lr=0。
- decoupled-drive（big bin，3 seeds）：sp10/alive QMC ≤ max(shift_p99, 0.01) 在 ≥2/3。
- ESN64（big bin，3 seeds）：QMC ≥10× 组织（任务可学）。
- 工作点证据：逐臂 `mean_u`、`r_mean`、`r_max`、`alive_sd`、`alive/N` 全部报告（不调整、只报告）。

## 4. 次要端点（全部探索，不承重、不计 FWER、不得改写主结论）

- **S1 p_tot（仅此）**：cap 收紧对 P 总量的 QMC 影响。pilot Δ_p_tot=+0.032（p_shift<0.001）。**p_tot 直接由 `u=min(r,cap)` 定义性决定，无独立信息量，只作描述，不得佐证 H_cap**。`summary3`（含 alive）跨 cap 也不解释（alive 由 cap/工作点直接决定），只打印数值。
- **S2 alive**：跨 cap 比较 alive QMC **禁止解释**（alive 直接由 cap/工作点决定）。
- **S3 幅度/uniform（big bin 3 seeds）**：低幅 vs 高幅、uniform 的 QMC；只作 v1 修正的上下文，禁止跨 mode 比较。
- **S4 cap off（big bin 3 seeds）**：仅描述（工作点不可比）。
- **S5**：MC_total、λ∈{0.1,1,10}（`metabolic_cap_dose` 的 `LAMBDA` 行）、P1/P2 train/test 漂移（DIAG 的 `p1_drift`/`p2_drift`）、lag 结构；全部仅报告，不参与判定。

## 5. 诚实先验（正式跑前）

- pilot（seed 7，共享基）sp10：Δ_debias=+0.0061，配对置换 p=0.001，shift p=0.075（**未过绑定阈值**）；p_tot Δ=+0.032（shift p<0.001）。即：若 8 seeds 复制，主结论可能是「sp10 不支持、p_tot 支持」——两者必须分开写，不得用 p_tot 救 sp10。
- 绝对量级小：sp10 QMC≈0.03（300 个二次基各 ~1e-4 方差），比 ESN（~35）低约 3 个量级。禁写「强非线性计算能力」。
- cap 是复合干预（pilot r_mean 0.03→0.41，r_p50/p90/p99 逐臂报告）；cap=1.5 让更多资源滞留在 r 中，系统进入不同的储存 regime。**即使 H_cap 支持，也不得写「饱和导致」**；必须并列给出备选解释「收紧 cap 改变了 r 储存/工作点」。
- 两臂世界 RNG seed 相同，但动力学不同 → 随机流会发散；不得称「同噪声实现」。
- 8 seeds 的条件功效有限；若不显著，只能写「未观察到」，不得写「趋势」。

## 6. 冻结口径模板与禁词（findings 必须以此开头）

**模板 A（支持）**：「在 base=0.5、amp=5、p=0.1、同一输入 s 与共享 PCA 基的配对条件下，x/8 seeds 的 Δ_debias(sp10)>0，符号计数检验单侧 p=…（<0.05），支持 H_cap：收紧 cap 参数（1.5 vs 2.0，复合干预）提高 sp10 QMC。只确立配对条件下 cap 参数的方向；不归因饱和机制；两臂各自 vs shift_p99 为纯报告，未过时不得声称任一臂具有绝对可测容量。」
**模板 B（不支持）**：「本工作点下未观察到收紧 cap 提高 sp10 QMC（p=…，x/8 正，mean Δ=…），不支持 H_cap。cap off、p_tot、summary3 的数值一律不作 H_cap 的替代证据；不写趋势。」
**模板 C（仅 p_tot 支持）**：「p_tot 在 cap 1.5 下更高（p=…），但 p_tot 由 u=min(r,cap) 定义性决定，无独立信息量，仅作描述；主判据 sp10 不支持 ⇒ 总体判定不支持。」
**模板 D（两臂不过 shift_p99 而 Δ 显著）**：「配对条件下收紧 cap 的相对优势成立；两臂绝对 QMC 未各自超过其 shift_p99，故只支持相对排序，不证明任一臂具有可测绝对容量。」

**禁词全表**（findings 逐条对照）：显著趋势/边缘显著/接近显著/marginally significant/suggestive/trend；「饱和导致/引起/提升容量」类机制因果；「H_cap 证实/证明/成立」（只许支持/不支持）；迁移；方差压缩；任何跨 mode 的 QMC 比较；用 cap off 作 H_cap 反证；「两臂各自具有显著容量」（辅助门未过时）；剂量-反应/单调性；「功效充分/足够」；「约 80% 功效」（只许按绑定符号检验的 63%/31% 写）；「p_tot 支持/佐证 H_cap」；「资源 regime 相同」；「同噪声实现」；把 S1–S5 写成确认；「探索性结果支持 H_cap」；引用 pilot 作证据；「强非线性计算能力」；alive 的跨 cap 解释；「去偏后仍高于 null」未做同尺度 z/比值时。

## 7. 运行与产物

- 主：`eval/run_cap_dose_official.sh`（pilot seed7 + self-pair seeds 201–202 + official 101–108，`metabolic_cap_dose`）；日志 `eval/nl-results/capdose-*.log`；聚合器 `eval/aggregate_cap_dose.awk`（精确符号翻转 256 配置 + K0 门 + 同尺度比值），输出 `eval/nl-results/capdose-summary.txt`。
- **self-pair K0**：cap_ref=cap_test=2.0，seeds 201–202；|Δ_debias(sp10)| ≤0.005 为通过（同名同 cap 两臂应完全相同）。
- 探索：`eval/run_capacity_nl_explore.sh`（3 seeds：A1 amp1、A4 uniform、A2 decouple、A2 ESN、A5 cap off；`metabolic_capacity_nl`）。
- pilot seed7 原始日志入库 `eval/nl-results/capdose-pilot-seed7.log`（不计入正式判读）。
- findings：`docs/cellflesh-③开机非线性容量化验-findings.md`（§6 模板与禁词表前置冻结，结果段待正式跑后填写）；codex 评审：`docs/codex-report-l3-③开机非线性容量化验-v5.1.md`。

## 8. 纪律

正式种子跑完后杀线不得改；实现 bug 先送 codex 审「是否助攻克终态目标」并记录前后结果；降级只允许「诚实降级口径」+ codex 确认。
