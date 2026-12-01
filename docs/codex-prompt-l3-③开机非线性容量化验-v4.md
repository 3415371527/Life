你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

背景：这是对 v3 FAIL 的 v4 修订。你 v3 的承重阻塞是：(1) cap on/off 工作点整体不同，不能证伪 H_sat；(2) shift null 太少/应绑定；(3) K2「方差压缩」不承重；(4) v1 修正只能组内比较；(5) 符号闸门 FWER/功效失控，K3 应降探索；(6) A3 3 seeds 与 K2 4/5 矛盾、A6 无价值、ESN/decouple 资源未写死。v4 逐条落实：

## v4 变更

1. **主判据改为 cap 剂量（同输入、同 seed、都截尾）**：A2c cap=1.5（sat 49.8%）vs A2 cap=2.0（sat 32.4%），base=0.5、amp=5、p=0.1。H_sat 预测 Δ=QMC_sp10(A2c)−QMC_sp10(A2)>0。判定：one-sided paired t-test（n=5）p<0.05 且 mean Δ>0 且 ≥4/5 seeds Δ>0。cap off（A5）降为探索，仅描述（明说工作点不可比，不作反证）。
2. **shift null 升 1000 次并绑定**：主判据读出器 sp10/alive 用 shift-p99；联合置换 1000 次仅报告。报告 null 均值、去偏 QMC=ΣR²−null_mean（避免 Σmax 正偏 floor）。
3. **K2 降描述**：删除「方差压缩」机制句与 Spearman 闸门；alive 随幅下降只描述（附 alive_sd/alive_cap），机制待定。不写「迁移」。
4. **跨 mode 禁比**：uniform 只做组内 vs null；「准线性」限定于单对 (3,7) 的线性-vs-全 QMC。
5. **统计**：只有 K1 承重（连续配对检验）；S1–S5 全部探索，不计 FWER。A3 升 5 seeds（用于描述幅度曲线）；A6 删除；ESN 只跑 A2；decouple 5 seeds。
6. **仪器**：train-only PCA/残余化/taps；λ=1 主、0.1/10 仅敏感性；PCA cum（相对 trace）+ top-10 残差 ≤0.05；P1/P2/alive 漂移 <15%；taps≤0.005；lr≤max(null,0.01)；ESN 归一化 train-only；补 sp16 vs esn16；A2c/A2 sat 差 ≥0.10 作操纵检查。

## 新播种 pilot（seed 7, amp5, cap 剂量；仅校准）

- cap=1.5：sat=0.4976，sp10 QMC=0.0471（shift 0.0258；debias 0.0413），alive=0.0212，MC sp10=0.684。
- cap=2.0：sat=0.3240，sp10 QMC=0.0323（shift 0.0208；debias 0.0272），alive=0.0301，MC sp10=0.960。
- cap=2.5：sat=0.2200，sp10=0.0376（shift 0.0225）——非单调（1.5>2.5>2.0），单 seed 无法判。
- cap off：sp10=0.0702（shift 0.0224），工作点不同，仅描述。
- 其他臂（同 seed）：A1 sp10=0.0038（shift 0.0222）/alive=0.1516（shift 0.0248）；A3 sp10=0.0337（shift 0.0320）/alive=0.0055；A4 uniform sp10=0.0352（shift 0.0129）/alive=0.0683（shift 0.0139）；decouple A2 sp10=0.0030/alive=0.0049。
- ESN64=35.5；taps=0；lr=0.005（null 0.0075）；PCA cum@3/10/16/50/128=0.946/0.950/0.953/1.000/1.000，conv_res=5.7e-3。

## v4 arms（正式种子 101–105）

A1 amp1 cap2（5）；A2 amp5 cap2（5）；A2c amp5 cap1.5（5，主）；A3 amp8 cap2（5）；A4 uniform（5）；A5 cap off amp5（3，探索）；A2 decouple（5）；A2 --esn（5）。总计约 33 次运行。

## v4 杀线

K0 仪器如上；K1 主判据如上；S1–S5 探索。

## 请只审 v4 是否可开工（不要复述 pilot）

1. cap=1.5 vs cap=2.0 是否真正排除了「工作点效应」？两者 sat 差 17pp、mean u 不同；H_sat 的正向预测（更严格 cap → 更高 QMC）是否与「更压缩 → 信息更少」的相反预测混淆？若 cap=1.5 反而更高，能否只归因于饱和？还需要什么（如 cap=1.75、匹配 mean u 的 base 调整、软饱和）？当前主判据的因果措辞上限是什么？
2. 单 seed pilot 的 Δ=+0.0148，而 shift-p99 约 0.021–0.026（两臂各自仅略高于 shift）。5 seeds 的 one-sided paired t-test 功效够吗？是否应改为「cap=1.5 与 cap=2 的 QMC 差异 > 两臂 shift-p99 之差」这类差中差判据？还是直接 pre-register 更大 n（如 8）？
3. shift-p99 绑定后，A2/A2c 各自的容量都只是边际（1.5–2.3×）。K1 若靠 Δ 显著但两臂各自不显著，结论该怎么写才不糊弄？
4. 「去偏 QMC=ΣR²−null_mean」是否比 Σmax(R²,0) 更好作为主统计量？差中差 Δ_debias 与 Δ_raw 哪个更合理？null_mean 是否应逐臂/逐 seed 分别算？
5. cap=2.5 的非单调（0.0376>0.0323）是否说明 cap 剂量关系本身不成立？是否应把剂量臂扩为 {1.5,2,2.5} 并检验单调性（5 seeds 单调性检验功效？），还是只保留 1.5 vs 2？
6. 资源/多重性：只有 K1 承重、S1–S5 探索，是否可接受？A5 只 3 seeds 且明说仅描述，是否可接受？decouple/ESN 5 seeds 是否必要？
7. 还有没有实现/统计上的泄漏、循环、伪影（尤其：cap 剂量同时改变 mean u、场增益、count 方差；PCA 在 cap 不同臂各自拟合；QMC 的 μ 用真值；残余化 taps 用 s_drive）？
8. 最终口径库：K1 支持/不支持/边际 三种情况各该怎么写？禁词清单请给全。

逐条给结论+承重杀线，末行 VERDICT。
