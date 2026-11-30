你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

# 背景

项目 `D:\game\game\Life`：AYANE 赛博生命体。三件已经落地的地基：

1. **尺子（eval，`D:\game\game\Life\eval\`）三腿已全验通**：
   - K1 可重复：lockstep 确定性步进（坐标排序枚举 + pathfinder 超时 + 固定 tick 预算），fitness 用**世界状态变化**（dug/placed），`dug=12` 两次零方差；**不用背包物品数**（拾取时序噪声，`logs` 8 vs 6 不可复现）。
   - K2 区分度：R0 空转=0 < R1 随机=0 < R2 贪心=12 < R3 聪明=15，死亡门 F=0。
   - K3 e2e：mind_server 脑自主爬 cp1→cp10 炼出铁锭，checkpoint SCORE 8/10。
   - L2 工具收益：持斧 dug=16 > 徒手 11。
2. **FEP 脑 = mind_server（Rust）**：`src/minecraft_mind.rs`。链路 `Observation → decide_oriented 定 goal（flee/eat/explore/rest）→ utility_decide(goal, obs) 效用 argmax 选 McAction（15 个，含 Mine/Craft/Place/Smelt）→ next_tech_step 沿 TECH_LADDER cp1–cp10 攀升`。`src/game_knowledge.rs` 存 TECH_LADDER 纯常识。
3. **已有「疑惑→RSI→造斧」端到端闭环**（`eval/rsi_agent.js`）：脑 self_model 疑惑 chop 慢 → rsi_trigger 提案造斧 → 合成全链真造 → 变快 66% → verifier 固化。诚实边界：这修的是**已知类型问题**（慢→造斧），不是「发明全新能力类别」。

用户指令：「尺子好了，FEP 脑上尺子评估 → 脑自身进化，下一步该怎么落实」。

# 我的方案（请逐条审）

**核心定位（先钉死，防滑）**：用 eval 尺子的可重复 fitness 作为选择信号，闭环驱动 mind_server 脑的**可进化决策参数**进化。必须分两层，不许混：

- **层A「参数进化」= 调旋钮（诚实可落地）**：进化 `utility_decide` 的效用权重、goal 切换阈值、`next_tech_step` 的攀升触发条件。对象是有限的标量/向量参数。
- **层B「结构进化」= 顶开上限（L5 前沿渐近线）**：脑自发产生新 McAction、新 goal 类型、自发发现非预注册的新技术。此层已证在当前尺度落实不了（cyber-life-rust 已证「库学习=压缩非归纳」；MC 侧「自发新能力类别」是 L5 渐近线）。

**我的主张：本方向只做层A，层B 显式 descope，不混入杀线。**

## 具体方案

1. **钉死可进化参数**：枚举 mind_server 决策链里哪些是「参数」（utility 权重向量、goal 阈值、tech 触发条件），哪些是「结构」（FEP 管线、McAction 枚举、TECH_LADDER 数据、argmax 结构写死）。结构冻结，只变参数。
2. **fitness = 尺子的可重复分数**（dug/placed/checkpoint SCORE），多种子（≥20），报 CI + 效应量（沿用「单 seed 点估计不可当杀线」教训）。
3. **进化算子 = 二选一（请裁决）**：
   - A 外环遗传式：变异参数 → 尺子打分 → 相对 rank 选择（复用 cyber-life-rust 的 `core/selection.rs` 相对 rank 结论）。
   - B 内环 RSI 式：脑自己「疑惑分数低」→ 提案改参数 → verifier → 固化（复用 `eval/self_model.js` + `rsi_trigger.js`）。用户措辞「脑自身进化」更贴 B，但 B 有自指风险（「自我指涉非 proper 才致过度自信」）。
4. **杀线（预注册）**：
   - 层A：进化后 fitness 多种子显著 > 进化前，且负对照（随机变异 / 随机参数）不优于基线，效应量达标。
   - 反「调旋钮冒充顶开上限」判据：进化后的脑**不得**产生「预注册参数空间之外」的新行为；若产生，说明不是参数进化，是结构泄漏了，本方向失败（诚实降级）。

# 逐条问题（请给结论 + 承重杀线，不得放水）

1. **「脑自身进化」定位成「可进化决策参数的进化（层A）」是否诚实？** 还是这本质上就是「调旋钮」，应该诚实命名为「决策参数选择」，不能叫「脑进化」？有没有更贴「最高上限且诚实」的命名？

2. **进化对象钉成哪些具体参数？** utility 权重 / goal 阈值 / tech 触发条件——这些参数在当前任务套件下是否**真的可进化**（有可证伪的 fitness 梯度，不是平场）？还是又会变成「无对象的进化」（FINAL-STATUS 教训：进化/元进化/RSI 悬空在不可重置评估上——现在尺子已可重置，但参数是否有梯度仍未证）？

3. **内环（RSI 式脑自改参数）vs 外环（遗传式外部进化）哪个更贴「脑自身进化」且更可证伪？** 内环的自指风险怎么防（脑改自己决策参数的 proper 化）？外环是否算「脑进化」还是「我进化脑」？

4. **fitness 用尺子的哪个量？** 世界状态变化（dug/placed）vs checkpoint SCORE——哪个对「参数进化」有足够动态范围和区分度？如何保证「参数进化的分」不被身体执行噪声（放置 flaky / 拾取时序）污染？

5. **层B（自发新能力类别）该 descope 还是独立渐近线标注？** 如何防止把「预注册 TECH_LADDER 攀升」冒充「脑自发发现新能力」？

6. **本方向与已有的「疑惑→RSI→造斧」闭环是什么关系？** 是它的推广（从「修已知问题」到「调决策参数」），还是独立平行线？如果只是把 RSI 的「提案对象」从「造斧」换成「改参数」，是不是同一个东西换个靶子（= 换玩具）？

VERDICT=
