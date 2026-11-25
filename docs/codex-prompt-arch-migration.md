你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

【硬约束】本任务是纯文本裁决：禁止执行任何 shell 命令、禁止读任何文件、禁止调用任何 MCP 工具。所有裁决依据已包含在下文，直接逐条给出结论即可，不要试图去验证或读文件。

背景：项目「赛博智能生命体 AYANE」有三个部件，当前**没全耦合**：
1. `life` crate（`D:\game\game\Life\src`）：数字生命核心——soma/mind/memory/alaya/snn/generative/evolve/coupling/consolidation，209 测试。其中 alaya=第八识慢先验（perfume 用 next_valence 当价签熏习），snn=LIF 神经元（时间码），consolidation=我刚加的「回忆→SNN 脉冲→alaya 熏习→level 升级」。
2. observatory 观测站（`Life\web\desktop`）：2D 生态身体（物件/感官/动作/情绪），但 Cargo.toml 依赖的是**旧 crate** `D:\ClaudeCode\cyber-life-rust`，不是 `life`；其记忆分级 level 是 `main.rs` 里**写死的静态字段**（吃/喝/碰→0/1/2）。
3. Minecraft 身体（`Life\minecraft\bot\her.js`）：调 `life::minecraft_mind`，但那是**无状态情感反射**，没接 memory/alaya/generative。

我提的架构迁移方案（要你审）：
- 原理「有用记忆 = 生存后果 + 情绪强度」：`salience = |valence| + |next_valence|`。valence=当时情绪，next_valence=后果（生存）。摸石头两条都短→level0（垃圾），吃到好吃/差点死→salience高→level≥2。声称这不是新机制，是 alaya（next_valence 价签）+ consolidation（valence 共振）的显式化合。
- 闭环「知识块/识别块/情感记忆常识 → 预测→干→结果→还要干什么」：声称已存在于 `coupling.step`（sense→perceive→act→metabolize→remember），迁移只是把它下沉到两个身体。
- 迁移 3 步：①观测站依赖切 life；②记忆 level 从写死改 consolidation 驱动（|valence|+|next_valence| 定初始 salience→level）；③Minecraft 桥从无状态反射升级为在 mind_server 里持常驻 Mind 跑完整 coupling.step。

逐条裁决：
1. `salience = |valence| + |next_valence|` 作为「有用记忆」判别，是否承重？有没有反例（比如一条 salience 低但实际该记的记忆，或 salience 高但实际是噪声的）？valence 和 next_valence 该同权相加，还是该加权？
2. 「闭环已存在于 coupling.step、迁移只是下沉」这个说法是否诚实？observatory 的 2D sim（cyber-life-niche 六件套）和 life 的 coupling 是不是两个独立实现、不是同一套？我把它说成「下沉」是否过度宣称？
3. 迁移 3 步是否完整？有没有漏掉的耦合点（比如 2D sim 的「情绪」是 sim.rs 里硬编码算的，要换成 life 的 valence，这步我漏没漏）？
4. 观测站的记忆是**中文文本**（"摸到一块石头"），life 的 memory 是**数值 Episode**（valence/action/next_valence）。要把文本记忆接进 consolidation，需要给每条文本配数值签名。这个桥接有没有坑（比如文本↔数值的映射会丢信息）？
5. 杀线 K1–K5 是否承重、可证伪？K4「Minecraft 跑帧后 memory/alaya 非空」是否够杀「真回路 vs 反射」？

末行 VERDICT=PASS/FAIL。
