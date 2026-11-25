你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

【硬约束】纯文本裁决：禁止执行任何命令、禁止读文件、禁止调用 MCP。所有依据已含在下文，直接裁决。

背景：项目「赛博智能生命体 AYANE」最终形态=**life（一个脑子）× 两个身体（observatory 2D、Minecraft）**。life 内部已强耦合（216 测试：soma/mind/memory/alaya/associative/consolidation/snn/evolve）。Minecraft 身体已接（minecraft_mind + associative.orient + outcome 学习）。observatory 2D 身体现已**自包含**（砍掉旧 crate cyber-life-rust，本地 RNG，能编译），但它的情绪是 `sim.rs` 里**硬编码算的**（valence 从「碰到了什么」直接算，一条硬编码规则），没接 life 的 mind/valence。

我准备做的「2D 身体接 life 情绪源」，要你审的是**该不该做、怎么做**：

方案 A（全整合/替换）：observatory `sim.rs` 的硬编码情绪删掉，改成每次 tick 把「感知（饥饿/渴/冷/触碰物件 stimulus_id）→ life 的 mind 出 valence + 动作」，2D 身体变成 life 的 body。你之前判这是「替换/移植」不是「下沉」（两套独立实现）。

方案 B（保留自包含 + 只共享身份约定）：observatory 保持自己的 2D 生态 sim（硬编码情绪），只共享 `stimulus_id` 约定（Food=1..Light=5），记忆 JSON 带 stimulus_id 供 life 的 associative 后续学习。2D 身体和 life 是**两个独立活体**，只在身份约定和记忆格式上对齐。

逐条裁决：
1. 方案 A 的「替换」成本是否被低估？observatory 的 2D sim 是 cyber-life-niche 六件套（物件/感官/动作/情绪），life 的 soma/mind 是代谢体×脑（能量设定点/自由能），两者的量纲和节拍是否真的能对接（energy∈[0,20] vs soma.energy 设定点、10Hz tick vs coupling.step 一次）？还是说 A 是「把 2D sim 重写成 life 的 body」的另一个大工程，不是「接情绪源」三个字能盖住的？
2. 方案 B 是否诚实？「两个独立活体 + 只共享 stimulus_id」算不算「耦合」？还是这只是「约定对齐」，不是「一条线运作」——用户明确要的是「各线各模块都耦合成一条线运作」，B 是否违背这个意图？
3. 有没有第三条路（C）：observatory 的 2D sim 只把「情绪」这一项换成 life 的 valence（保留 2D 生态的物件/感官/动作，只换情绪源），既不是全替换也不是全独立？这条路是否可行、是否最小诚实？
4. 「一条线运作」在 life crate 内部（soma/mind/memory/alaya/associative/consolidation/snn 串成一个 step 循环）是否**比**「把 2D 身体接进来」更优先、更该先做？还是必须先接身体才算「一条线」？
5. 整体：最终「一条线」的诚实定义应该是什么——是 life 内部一条 loop 全跑通，还是 life+两个身体物理上同一条数据流？

末行 VERDICT=PASS/FAIL。
