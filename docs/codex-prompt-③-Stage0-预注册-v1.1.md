你是对抗评审（第二路）。只审 Stage 0 预注册 v1.1 是否修掉你 v1 FAIL 的四条承重（A 基板未定义、B 能量尺度自相矛盾、C 可赢性未钉、D train/test 丢失）。不放水。末行 `VERDICT=PASS/FAIL`。

v1.1 已重写 `docs/PREREGISTRATION-③-Stage0-预测行动代谢.md`：

## A 基板
- 逐项钉死 p1/p2/r 更新：`r += g_in*F (g_in=0.5)`；`u=min(r,2)`；双类型各 0.5u；扩散 5 点 0.05；p1,p2≥3 复制到 dead 邻格、p 减 3、突变 0.005；5%/tick 死亡；`p*=decay`。与 `metabolic_cap_dose.rs` 一致。
- S1 全部 decay=0.95；S2 新生 decay~log-uniform[0.85,0.99]；仅此不同。
- forager↔组织单向：组织读 F；forager 只读 P 场；F 局部消耗只影响下一 tick 输入。
- 更新顺序：①食物场更新→②forager 用上一 tick 末 P 场+E+上一动作+当前 cue 选动作→③移动/成本/捕获/局部消耗 30%→④组织 tick（当前 F）→⑤记录。

## B 能量
- 主指标=生存时间（上限 2000）；次=净能量；E0=1.0；c_maint=0.0005 固定；pilot 9/10 解 c_move/c_cap 使随机中位生存≈1000±15%、oracle=2000；可赢性门 oracle 净能量 > 贪心 +20%，否则 Stage 0 作废（不调参重跑，任务重设计=新预注册）。

## C 可赢性/任务
- 斑块 σ=1.5、|v|=0.8、200 tick 换向（允许反向）；forager 1 格/tick；cue=v+N(0,0.5²)；Δ=20；F 局部消耗 30%。
- oracle=知道 t+Δ 位置、朝其移动（同成本）；贪心=5×5 当前 F 最高方向。

## D train/test
- train 601–608；test 501–508；不相交；C1/cue-AR1/线性/C2 全部 train 拟合/进化，test 只评估；best-control 在 train 选出，test 上比；ε=10% best-control 的 train 均值；Step1/2 test 配对、块置换（块=200）、α=0.025/Holm。

## 其他
- 基因组算术修正：C2 27→8→8→5：320 权重+21 偏置=341 符号=682bit=86B，容器 96B；线性 135+5=140 符号=280bit=35B，同 96B 容器；2-bit 码/序/反射突变 0.05/符号/neutral 不突变。
- 观测 27 维（3×3×2 块平均 P1/P2 + E/E0 + 12×12 alive/144 + 上一动作 one-hot5 + cue2）。
- 随机重连保分布；统计场=空间打乱保边际；shuffle=时间平移 100–500；阈值关断 identity；无行动/随机=sanity 不入 max。
- 反炼狱：冻结世界/任务/观测/动作/基板/架构/种子/进化超参；每格一次；pilot 排除；B5 新格自带 S1/S2（不重查 C1）只跑一次；B4 禁加 seed。

请只审：
1. A 基板方程/顺序/耦合/alive 是否可执行？S1/S2 仅 decay 不同是否成立？有没有隐含的 forager 提前看到当前 F 或组织用同一 tick P 场的泄漏？
2. B 生存锚+三角+可赢性门 20% 是否解决退化？pilot 校准是否仍可能按结果调参？两参数两目标是否可解？
3. C 可赢性：oracle/贪心/速度/换向/σ/Δ 是否让任务可判别而非结构性不可过？20% 门是否合理？
4. D train/test、best-control、ε、Step1/2 是否承重？n=8 条件功效是否如实？
5. 基因组算术/编码/突变/对等预算是否成立？
6. 还有承重阻塞吗？若 PASS，第一条实现做什么；若 FAIL，只列承重阻塞。

逐条结论 + 承重杀线，末行 VERDICT。
