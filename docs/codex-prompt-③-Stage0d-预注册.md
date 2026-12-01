你是对抗评审（第二路）。只审 Stage 0d 预注册 v1.0 是否可开工；不放水。末行 `VERDICT=PASS/FAIL`。

背景：Stage 0c memoryless 被你判 FAIL（硬滤器架空）。Stage 0d 按你修法 1「弱化 cue 本身（降维）」：

`docs/PREREGISTRATION-③-Stage0d-部分cue拦截.md`
- 世界/基板/能量/观测/控制器/统计/§1.1 数值转换/RNG 全部沿用 Stage 0b v1.6/v1.8；唯一改动：**控制器 cue = x 坐标 + N(0,5²)（1 维），y 不给；组织输入仍是完整 2D cue 场（centered at true p_k, σ=3）**——身体 P 场可补 y。
- 观测 59→58 维（cue 2→1）；C2 58→8→8→5：568 权重+21 偏置=589 符号=147.25B，容器 160B；线性 290+5=295 符号=73.75B。
- **真 20-tick cue-AR1(x-only) 放回 Step1 max**；Step1 max = 8 臂 {x-only cue-AR1(20tick), 贪心, 无行动, 随机, 线性-无cue, 随机重连-无cue, 统计场-无cue, shuffle-无cue}；C2 > max+ε；ε=max(0.10|m|,0.05)。
- 贪心追当前活跃斑块（不用 cue）；cue-ablated 非预测版 = cue_x=0 + 组织输入去 cue_field（只 patch）。
- oracle 知道 x,y；pilot 7 条件同 0c 加 **oracle−cue-AR1(x-only) ≥ max(0.10|cue|,0.05)**；全灭⇒VOID；正式门 max(8 臂)>0 且 oracle>max+ε；回退。
- 理由：cue-AR1 只知道 x、把 y 留在原地，身体 P 场（完整 2D cue 场）可补 y——身体增量结构性可测；C2 仍须赢真 20-tick AR1（不架空硬滤器）。

请只审：
1. x-only cue + 完整 2D 组织 cue 场，是否真正让身体补 y 结构性可测、同时真 AR1 在 Step1 max（不架空纲领 v4 §3.7/§4.1）？
2. 58/589/160B/295 算术；观察 cue_x 1 维 vs 组织 2D cue 场是否无泄漏（C2 只能经 P 场看 y）？
3. 7 条件（尤其第 7 条 oracle−cue≥ε）会不会与随机中位/oracle 全 300 空集？是否需要先 dry-run x-only 臂再冻结？
4. 8 臂基数/回退/文本是否一致？还有承重阻塞吗？
5. 若 PASS，正式实现第一条做什么；若 FAIL，只列承重阻塞。

逐条结论 + 承重杀线，末行 VERDICT。
