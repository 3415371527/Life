1. **不承重。** `salience = |valence| + |next_valence|` 是启发式而非可辩护的「有用记忆」判别。反例两侧都有：低 salience 却该记——中性新刺激/潜伏学习（现在无后果、之后才成为预测线索的线索会被当垃圾丢掉）；高 salience 却是噪声——高后果事件里碰巧在场的无关刺激会被误记成因果（迷信式条件化），因为没有任何 contingency/相关性控制（ΔP、Rescorla-Wagner）。同权相加无依据：valence 是即时情绪的噪声代理，next_valence 才是生存真值，二者量纲不同、且可能共线（valence 常由同一系统产出），直接等权相加是尺度错位加双重计数。应加权：next_valence 权重高于 valence，且各自归一化，并补 novelty 与 contingency 项才能堵住两侧反例。绝对值只配当过滤标量，符号信息必须留在 Episode 里。「不是新机制、是化合」属偷换：有原子不等于有这个化合物，取绝对值和加等权都是新决策。

2. **过度宣称，不诚实。** observatory 的 2D sim（六件套物件/感官/动作/情绪，且依赖旧 crate `cyber-life-rust`）和 life 的 `coupling` 是两套独立实现；`coupling.step` 的闭环只存在于 life 内部，并不存在于 observatory 身体里。observatory 自己有一条硬编码 loop（sim.rs 算情绪、main.rs 写死 level），要把它拆掉换成 life 的 coupling，这是替换/移植，不是把同一套「下沉」。说「只是下沉」最小化了接口改造成本（物件/动作重编码、情绪源切换、节拍对齐）和替换风险。

3. **不完整，漏了关键耦合点。** 最大的漏正是你点的那条：2D sim 的情绪在 sim.rs 硬编码算，必须换成 life 的 valence，否则 salience 里喂的 valence 还是旧身体自己的硬编码情绪，所谓「consolidation 驱动」名不副实。此外还漏：每个身体的 next_valence（生存/奖励函数）未定义（吃→饱腹+、受伤→−、摸石头→0）；物件/动作到 life Episode.action/识别块的编码桥；coupling.step 与 2D tick / Minecraft frame 的节拍对应；SNN 时间码的时间推进（无状态反射没有时间序列，升级持久 Mind 时必须提供，否则「回忆→脉冲」不成立）；mind_server 持久化与单/多 Mind 共享；generative 是否接进两个身体。

4. **有坑，核心坑是「身份 vs 评价」坍缩。** 把「摸到一块石头」压成 (valence, action, next_valence) 时，石头这个对象身份丢了：「摸石头」和「摸树」在 action 与 valence 相同时变成同一条，识别块失去区分度，consolidation 学不到「是哪个刺激预测了后果」。三个数是该记忆的评价元数据，不是内容的身份键。次坑：开放物件 OOV、映射必须跨运行确定（否则签名漂移无法累积）、数值量纲要归一化到 SNN/alaya 的量程、一句话多命题拆分、中文质地/语境信息三个数装不下（generative 要生成文本就吃不到）。修法：文本保留为稳定 ID/embedding 当身份键，三个数只作附加元数据，不要整体替换。

5. **不承重、不可证伪。** 题面根本没把 K1–K5 列全，只有 K4 被给出，集合无从评估。K4「跑帧后 memory/alaya 非空」是必要不充分，杀不掉「真回路 vs 反射」：无状态反射照样可以每帧 append 一条默认记录，memory/alaya 照样非空；非空区分不了「回路」和「反射+日志」，也区分不了「有用记忆」和「满仓 level0 垃圾」。要杀反射假设，至少要有受控刺激脚本（注入摸/吃/濒死）下检查 SNN 有时间码脉冲迹、alaya 按 next_valence 熏习更新、高 salience 真升 level 而低不升、level 排序与 ground truth 一致且非写死、以及记忆反向改变后续行为（闭环闭合）。K4 只在「空 vs 非空」上弱可证伪，判别力过低，几乎恒真。

VERDICT=FAIL