你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

背景：细胞血肉项目，五段桥 ③=信息处理。v1 用组织 P1/P2 空间场（512 维）测 reservoir 容量，结论是「准线性区间、无增量容量；非线性未开机」。用户指定下一步：用低频瞬态脉冲触发消费饱和/复制阈值，把非线性开机，再测容量。

我先做了 pilot（seed 7，正式种子 101-105 之后才跑），发现 v1 有三处要更正：
1. v1 说「输入<2 避免饱和」不成立：r 在死亡格点累积不消费，新细胞出生到久死格点 r≫2。pilot 实测 base=0.5 均匀输入 sat_frac≈2.6%（出生爆发型）。
2. v1 的单对目标 R² 功效不足。用 300 个 lag 对的二阶记忆容量 QMC=Σ max(R²((s(t-k)-μ)(s(t-l)-μ)),0) 测：均匀输入下 summary3 QMC=0.52 vs null p99=0.007；空间 PCA 只读到 ~0.01。漏掉的是「活细胞数」载体——它不在 P1/P2 场里。
3. v1 的 raw-512 ridge 数值病态（测试 R² 可到 -0.3）；PCA 截断是必要的。

本轮设计（预注册已写：docs/PREREGISTRATION-L3-子目标3-③开机非线性容量化验.md）：
- 输入：R_t = base + amp·s_t，s_t~Bernoulli(0.1) 同一序列；固定 base=0.5,p=0.1 扫 amp∈{1,5,8}（A1/A2/A3），加 uniform 臂 A4（v1 输入），加等均值臂 base=0.1/amp=5、base=0.4/amp=2。
- 组织：64×64 格点，消费 u=min(r,2)，复制阈值 p1,p2≥3，5%/tick 死亡，p 场 decay=0.95、diffusion=0.05。
- 读出：summary3 / p_tot / alive / P 场 PCA-K（3,10,50,128）/ sp10alive / sp50alive / linear_reservoir（512 异质 γ，线性零模型）/ taps（s_drive 的 25 个延迟，线性天花板）/ ESN（512 tanh，正对照）。ridge λ=1，train 标准化，train/test 各 ~10000。
- 任务：MC_total(k=0..24)；QMC 全 300 lag 对，μ 用生成式真值；**目标对 taps 做残余化**（train 拟合、test 应用），使线性读出器按构造≈0；单对 product23/37 residual；NARMA-10（不残余化）。
- 零分布：QMC 的联合置换 null（200 次，同一置换打乱 300 个 test 目标）；decoupled-drive null（用同边缘的 s 随机置换驱动世界/lr/taps/esn，目标仍用原 s，应≈null）；taps 残余化后必须≈0；lr 必须≤null 量级；ESN 必须≫组织。

pilot（seed 7）关键数字：
- sat_frac：A1 0.7%，A2 31%，A3 52%，A4 3.2%。
- QMC（残余化后，null p99 在括号）：A1 sp10=0.006(0.008)，alive=0.222(0.006)，summary=0.423(0.005)；A2 sp10=0.077(0.007)，alive=0.044(0.008)，sp50=0.049(0.003)，sp128=0.027(0.003)；A3 sp10=0.072(0.008)，sp128=0.053(0.004)；A4 alive=0.148(0.007)，summary=0.521(0.007)，sp10=0.014(0.008)，sp50/sp128=0。
- A2 top lag pairs (2,3),(3,4)；A3 top (6,7),(5,6),(7,8)。
- MC_total(sp10)：A1 0.997，A2 0.914，A3 0.648。
- ESN64 QMC=35.5（top pair 0.998）；taps QMC=0；lr QMC≈0.0003；decoupled-drive A2：全部 QMC≈0，MC≈0。
- 残余化前 taps QMC=0.126（有限窗经验均值 μ̂≠p 造成线性泄漏）；改用真 μ 并残余化后=0。
- 等均值 A2m(base0.1/amp5, mean0.6, sat27%) sp10=0.016；B2m(base0.4/amp2, mean0.6, sat12%) sp10=0.050。

我的杀线（正式种子 {101..105}，冻结）：K0 仪器（A2/A3 sat≥0.2 且≥10×A1；taps≤0.005；lr≤null+0.01；decouple≈null；漂移<15%）；K1 QMC_sp10(A2)>null 5/5 且 A2−A1>0 5/5 且均差≥0.02；K2 A3 类似 ≥4/5；K3 alive(A1)>null 5/5 且 A1−A2>0 ≥4/5 且均差≥0.05；K4 A4 alive>null ≥4/5；K5 ESN64≥10×sp10 每 seed；K6 A3 top-pair 平均 lag>A2 ≥4/5（机制次要）；K7 报告 MC 下降。

请逐条审（尤其抓设计漏洞，不是复述结果）：

1. QMC=Σ_{300 对} max(R²,0) 是合法的「二阶记忆容量」吗？目标对 taps 残余化（train 拟合、test 应用）会不会把真非线性信号也削掉、或引入 train/test 不对称？残余化后的 R² 语义（相对于残余方差）是否还能跨读出器/跨 arm 比较？
2. 联合置换 null（同一置换打乱 test 目标，预测固定）是否足够？还需要 negative control（如把状态与输入解耦，已做 decoupled-drive）或 label-shuffle retrain 吗？p99 用 200 次是否够？
3. 「活细胞数是二阶容量载体」这个定位是否可信？alive 是 1 维慢变量，QMC 0.22 是 300 对的和（每对 ~7e-4）。会不会是种群趋近容量上限的慢漂移 + 有限 test 窗造成的伪相关？decoupled-drive 为 0 是否已足够排除？还需什么（如 detrend alive、或匹配慢变量的 surrogate）？
4. A2/A3 的 mean input 随 amp 从 0.6→1.0→1.3。固定 base 的剂量-反应 + 等均值臂能否把「饱和」与「均值/工作点」分开？等均值臂 pilot 不自洽（base0.4/amp2 sp10=0.050 vs base0.1/amp5 sp10=0.016），说明什么？K6 的 lag 后移是否足以当机制证据？
5. ESN 正对照 QMC=35.5 是否公平（输入 z-score、tanh、PCA-64）？它会不会把「任务简单」误当「组织弱」？组织 QMC≈0.07 与 ESN 的 3 个量级差，是否是 PCA 截断/读出维度的假差距（ESN 也是 PCA-64）？
6. K3 的「载体迁移」判据是否过强/过弱？A1 alive QMC 0.22 vs A2 0.044；但 A1 的 sat 0.7% 仍有出生爆发饱和——能否说 A1 是「饱和关」？如果不能，K3 的「饱和把容量从计数赶到场」是否过度归因？
7. v1 修正（K4：均匀输入 alive QMC 0.148）是否站得住？v1 原结论是「准线性 + 无增量容量」，现在说「P 场读出准线性、但 alive 载体有二阶容量」。有没有更简单的解释（如 alive 只是输入的低通积分，QMC 是有限样本）？
8. 杀线数字与样本量：5 seeds、配对符号检验（5/5 的 p=1/32）够吗？K1 的均差 ≥0.02 是否合理（pilot 0.071）？是否该改用效应量/CI 而非硬数字？多重比较（3 个 arm × 多读出）该如何控制？
9. 实现风险：QMC 残余化用 taps 的 Gram（train）与 test 应用；s_drive 在 decouple 模式下驱动世界但目标用原 s——这个 null 是否真的能排除慢状态伪影？PCA 在 train 上拟合（无监督）是否泄漏？ridge λ=1 跨 K 固定是否仍是混杂（v1 codex 曾批）？要不要 λ 扫描/交叉验证？
10. 最终结论口径：如果正式跑复制 pilot，你建议的诚实表述是什么？哪些话不能说（防过度声称）？如果 K1 失败但 K3 通过，结论该怎么写？

逐条给结论+承重杀线，末行 VERDICT。
