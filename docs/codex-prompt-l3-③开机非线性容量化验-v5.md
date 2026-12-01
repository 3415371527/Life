你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

这是 v5：对你 v4 FAIL 的 L1–L4 逐条落实。只审 v5 是否可开工。

## L1 落实：假设改名 H_cap，不再称饱和因果
- 主问题：同一输入/seed/共享 PCA 基下，cap 1.5 vs 2.0 的配对 QMC 差。结论只许「配对条件下收紧 cap 的 QMC 更高/不更高」。
- 工作点证据逐臂报告：pilot cap2 r_mean=0.03/r_max=3.5；cap1.5 r_mean=0.41/r_max=5.0；mean_u 1.0505 vs 1.0504；sat 0.324 vs 0.498。cap off 仅探索，不作反证。

## L2 落实：n=8 + 精确符号翻转检验 + MDE
- 正式种子 101–108。主检验 = 逐 seed Δ_debias 的精确符号翻转置换（2⁸=256，p_min=0.0039）+ 单侧配对 t 次级；判定 p<0.05 且 mean>0 且 ≥6/8 正。
- 预注册 MDE：σ_Δ≈0.006/Δ≈0.006（d≈1）时 8 seeds 约 80%；σ_Δ≈0.01 时约 35%。未达 α 即「不支持」，不设趋势档。

## L3 落实：去偏主统计量
- 主统计量 `Δ_debias = (QMC_test − nullmean_test) − (QMC_ref − nullmean_ref)`；nullmean 逐臂逐 seed（1000 次联合置换）。同尺度报告 (QMC−nullmean)/(shift_p99−nullmean) 与 z；Δ_raw 仅 robustness。

## L4 落实：共享管线（新专用 binary `metabolic_cap_dose.rs`）
- 两臂同进程、同 s、同世界 RNG seed。
- PCA 只在 ref（cap2）train 拟合一次，两臂投同一基；标准化统计只用 ref train；taps 残余化只拟合一次（taps/目标两臂完全相同）。
- 每个 permutation/shift draw 同时作用于两臂 → Δ 的配对 null（pilot：seed7 sp10 Δ_debias=+0.0061，p_perm=0.001，p_shift=0.075；p_tot Δ=+0.032，p_shift<0.001）。
- 300 对全用，无 top-K 挑选；top 对仅描述。
- 线性控制：lr 两臂完全相同（Δ=0，QMC=0.005，shift99=0.0297）；taps QMC=0、Δ=0（sanity）。
- PCA cum@10=0.950，conv_res=5.7e-3。

## v5 主判据与端点
- 主：sp10 的 Δ_debias 8-seed 符号翻转检验（如上）。
- 辅助纯报告：两臂各自 vs shift_p99；逐 seed 配对 p。
- S1 p_tot/summary（pilot Δ_p_tot=+0.032，p_shift<0.001；Δ_summary=+0.015，p_shift=0.004）：**定义性耦合，只描述**。
- S2 alive 跨 cap 禁止解释。
- S3/S4/S5：big bin 3 seeds 探索（低幅/uniform/decouple/ESN/cap off），不计入主结论。
- 仪器 K0：sat 差≥0.10；漂移<15%；conv_res≤0.05；taps≤0.005 且 Δ=0；lr≤max(shift,0.01) 且 Δ=0；decouple/ESN 各 3 seeds 通过；工作点全报。

## 请只审 v5

1. H_cap（复合干预）措辞 + 工作点报告，是否已把 v4 的「饱和归因」漏洞关死？还缺什么（如 cap=1.5 的 r_mean 增长是否说明系统进入不同存储 regime，需要额外报告 r 的分布/饱和细胞比例）？
2. n=8 符号翻转 + 去偏 Δ 的主检验是否成立？MDE 声明（σ 未知、条件功效）是否诚实充分？sp10 的 pilot Δ 只有 0.006 而 shift p=0.075，是否应直接判「功效不足、实验不做」？还是 8 seeds 值得跑？
3. 共享 PCA 基/标准化/残余化是否真正消除跨臂不可比？taps=0 与 lr Δ=0 的 sanity 够吗？是否需要把 lr 也放进共享基（它本来就是同输入同特征）？
4. p_tot 的定义性耦合（cap 直接改 u）是否使其在 S1 里没有信息量？是否应把 p_tot 从 S1 删除，只留 summary（也部分耦合）？还是保留但加更强的「非定义性」控制臂（如 cap 不变、改 u 的另一切法）？
5. 判定若「sp10 不支持、p_tot 支持」，预注册是否已写死不拿 p_tot 救 sp10？若两臂各自都不过 shift_p99 而 Δ 显著，口径是否已写死（只支持相对排序）？
6. 探索臂只 3 seeds、主结论不依赖，是否可接受？资源账目：主 8 seeds × 1 次两臂同进程；探索 4 臂 ×3 seeds。是否有遗漏的必做仪器？
7. 还有任何泄漏/循环/伪影：共享基在 ref train 拟合后用 test 评估；null 的联合置换/移位同 draw 作用两臂；Δ_debias 用各自 nullmean；r_mean 只报告不调整。
8. 给出 v5 若 PASS 后的最终口径模板（支持/不支持/仅 p_tot 支持），以及仍必须禁写的词。

逐条结论 + 承重杀线，末行 VERDICT。
