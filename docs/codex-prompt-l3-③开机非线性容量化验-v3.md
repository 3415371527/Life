你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

背景：这是对上一轮 FAIL 评审的 v3 修订预注册。上一轮你判 FAIL 的四条是：(a) 跨 seed 共享 s 序列的仪器缺陷；(b) 等均值臂自证「饱和因果」不可判；(c) K3「载体迁移」过度归因；(d) 单 seed 校准的硬阈值/4/5 门槛。以下逐条说明改了什么，并给出**新播种 pilot（seed 7）**——修复播种后结果与旧 pilot 显著不同，故事被翻转。

## v3 修复

1. **播种**：`s` 由 `12345 ^ seed·φ` 生成；同 seed 各 arm 共享 s（配对），不同 seed 不同序列。旧 pilot 的跨 seed 共享已删除。
2. **饱和因果改为可证伪的主问题 H_sat**：不用「高幅 vs 低幅」（混杂 mean/方差），改为**同一输入、同一 seed 下的 cap 消融**：cap on `u=min(r,2)` vs cap off `u=r`（复制阈值/死亡/扩散不变）。H_sat 预测 cap off 降低 P 场 QMC；反证判据：cap off 下降 <20%（或上升）在 ≥4/5 seeds ⇒ H_sat 拒绝。
3. **K3 降级**：不再说「迁移」。改为「计数载体在低幅下带显著二阶容量；其随幅下降与 alive 方差压缩（alive_cap 0.936→0.950，sd 62.7→16.0）一致」。报告 interaction 仅作探索，不承重。
4. **阈值**：主判据要求同时超过**联合置换 null（1000 次）与循环移位 null（200 次）**；报告逐 seed 值、mean±sd、符号数、null 均值/p99/shift-p99/3×null-mean；4/5 类闸门明示为探索。
5. **ESN 归一化改 train-only**（不碰 test）；补 sp16 vs esn16 同维对照；量级表述降为「≥2 个量级」。
6. **仪器**：PCA 累计方差（相对 trace）+ top-10 残差 `conv_res`（>0.05 判 FAIL）；λ∈{0.1,1,10} QMC 敏感性；P1/P2 漂移；alive sd/cap；taps 残余化后 ≤0.005；lr≤null+0.01；decoupled-drive。

## 新播种 pilot（seed 7；仅校准，正式 101–105）

QMC（残余化后，λ=1；括号=置换 p99 / shift-p99）：
- **A1**（amp1, sat0.7%）：sp10=0.0038（null 0.0098 / shift 0.0222）→ 不显著；alive=0.1516（0.0095 / 0.0248）→ 显著；summary=0.5026；sp10alive=0.4024。
- **A2**（amp5, sat32%）：sp10=0.0323（0.0085 / 0.0217）→ 仅 1.5× shift；alive=0.0301（0.0117 / 0.0454）→ 低于 shift；summary=0.0452；p_tot=0.0206；MC sp10=0.960。
- **A3**（amp8, sat55%）：sp10=0.0337（0.0098 / 0.0320）→ ≈shift；alive=0.0055（低于 null）；MC sp10=0.616。
- **A4**（uniform, sat3.2%）：sp10=0.0352（0.0082 / 0.0129）→ 2.7× shift；alive=0.0683（0.0061 / 0.0139）→ 4.9× shift；summary=0.5524；sp10alive=0.5140。
- **A5（cap off, amp5, sat=0）**：sp10=0.0702（0.0095 / 0.0224）→ 3.1× shift；alive=0.0372；MC sp10=1.112。
- **A2b**（amp3, sat13%）：sp10=0.0396（0.0089 / 0.0177）→ 2.2× shift；alive=0.0993（0.0119 / 0.0550）。
- **decouple A2**：sp10=0.0030、alive=0.0049（全≈null）。
- **ESN64**（train-only z-score）：QMC=35.5（top 对 ≈0.998）；taps=0；lr=0.005（null 0.0075）。
- PCA：cum@3/10/16/50/128=0.946/0.950/0.953/1.000/1.000；conv_res_top10=5.7e-3。

## v3 杀线（正式 {101..105} 冻结）

- K0 仪器：A2 sat≥0.20；alive/P1/P2 漂移<15%；conv_res≤0.05；taps≤0.005；lr≤max(null,0.01)；decouple≤max(shift,0.01)。
- **K1（主）**：H_sat 预测 `QMC_sp10(A5) < 0.5×QMC_sp10(A2)`。反证：`A5−A2 ≥ −0.2×A2` 在 ≥4/5 ⇒ H_sat 拒绝（pilot 为 +0.038，反证方向）。
- K2：alive(A1)>shift-p99 在 ≥4/5 且平均≥0.03；`alive(A1)−alive(A3)>0` 在 ≥4/5；alive QMC 与 alive_sd 跨 arm 正相关（Spearman>0）。
- K3：sp10(A2)>shift-p99 在 ≥4/5；`A2−A1>0` 在 ≥4/5；均差≥0.015。措辞限定「输入制度效应」。
- K4：A4 的 sp10>shift-p99（≥4/5，均≥0.02）且 alive>shift-p99（≥4/5，均≥0.03）；v1 修正限定为「单对读出成立、QMC 全对不成立」。
- K5：esn64 ≥10× 组织每 seed。
- K6：decoupled ≈null（≥4/5）。
- K7：A3/A6/A2b/lag 结构/等均值臂=探索。

## 请逐条审（只审 v3 是否可开工，不要复述 pilot）

1. **K1 的 cap 消融是否足以证伪 H_sat？** cap off 也改变了 p 生产量/工作点（u=r 让场更强），所以「cap off 不降反升」可能被「工作点变化」解释，而不是「cap 非因果」。要证伪 H_sat，是否需要同工作点的 cap 操纵（如 cap=2 vs cap=1.5，或只对 r>2 的部分做软饱和）？当前 v3 的结论词「H_sat 拒绝」会不会过强？如果过强，应该改成什么措辞/加什么对照？
2. **循环移位 null 比置换 null 严格 ~2–3 倍（pilot sp10：0.0085 vs 0.0217）**。这个差异合理吗（目标 i.i.d.、预测自相关、同一 shift 作用于 300 对）？shift 是否过度保守导致 K3 只有边际显著（A2 1.5×）？主判据同时要求两个 null 是否合理，还是应以 shift 为准？
3. **K2 的「alive 容量随幅下降 = 方差压缩」**：pilot alive QMC 0.152→0.006，sd 62.7→16.0，cap 0.936→0.950。相关性能否当证据（跨 arm 只有 5 个点，且 sd 与 mean 共变）？是否需要逐 seed 的 alive QMC vs sd 相关（同 arm 内 sd 也有波动）？「方差压缩」是否需要显式控制（如用 alive/mean 或 logit 变换后重测）？
4. **v1 修正（K4）**：uniform 下 sp10=0.035（shift 0.0129）、alive=0.068（shift 0.0139）。v1 原结论「P 场准线性、无增量容量」只在单对 (3,7) 下成立。这个修正是否站得住？uniform 与 pulse 的 QMC 基不同（对角项/连续 vs Bernoulli），K4 是否只能做「组内 vs null」而不能跨 mode 比较？请确认口径。
5. **样本/阈值**：5 seeds、4/5 符号、均差 0.015/0.03——在 pilot 的 shift 边际性下，K3 的功效够吗？是否应把 K3 降为探索、只保留 K1/K2/K4 为主？主判据只留 K1（cap 反证）是否更干净？
6. **探索臂 A3/A6/A2b 与 ESN**：A3/A6 只 3 seeds，是否值得跑？ESN 每 seed 跑 A1/A2 是否必要，还是只 A2？等均值臂已从 v3 删除（pilot 不自洽），是否应保留为探索？
7. **实现细节**：残余化的 λ 与读出 λ 联动（同一 λ）；PCA 在 train 拟合；QMC null 的同一置换作用于全部 300 对；shift null 对 sp10/alive；1000/200 次。这些是否还有泄漏/循环？QMC 的 Σmax(R²,0) 在 null 均值 >0 时是否应改用 Σ(R²−null_mean) 或仅报超阈对比例？
8. **最终口径**：如果正式复制 pilot（A5>A2，alive 随幅降），你建议的诚实结论是什么？哪些词必须禁？如果 K1 反证成立但 K3 只有边际，结论该怎么写？如果 K1 不成立（cap off 确实降），又该怎么写？

逐条给结论+承重杀线，末行 VERDICT。
