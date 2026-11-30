已对照仓库核验关键文件（`src/minecraft_mind.rs`、`src/game_knowledge.rs`、`eval/brain_agent.js`、`eval/curriculum.js`、`eval/lockstep.js`、`eval/rsi_trigger.js`、`eval/rsi_agent.js`）。以下逐条给出结论与承重杀线，不放水。

**1. 「脑自身进化」的命名**
- 结论：不诚实，应命名「决策参数选择/参数搜索」。`decide` 是无状态反射，阈值与权重全部写死（`src/minecraft_mind.rs:465`，`src/minecraft_mind.rs:476`、`src/minecraft_mind.rs:499`）；层A 改的是数值旋钮，不改生成机制，叫「脑进化」是过度声称。最高上限且诚实的命名：`evolvable decision-parameter layer` /「决策参数进化（parameter evolution）」。
- 承重杀线：任何立项/PR/最终报告出现「脑自身进化 / 脑进化 / 自发」而无「参数搜索」限定词 → FAIL；把选出的参数向量表述为「脑长出了 X」→ FAIL。

**2. 进化对象是否存在可证伪梯度**
- 结论：未证，且从代码可推为**平场**，本项是致命伤。K3 里 `buildObservation` 把 `food=20 / thirst=0 / cold=0 / is_night=false / threat=null / risk_aversion=1.0` 全部钉死（`eval/brain_agent.js:64`、`eval/brain_agent.js:71-75`、`eval/brain_agent.js:89`）；于是 `valence=+1.0 → v=100 > explore_threshold → goal=explore`，而 `explore` 与 `rest` 两分支都直接进 `next_tech_step`（`src/minecraft_mind.rs:507`、`src/minecraft_mind.rs:300` 附近的 explore/rest 分支）。`utility_decide` 的权重只在 `eat` 分支和 `rest` 空阶梯 fallback 生效，K3 基本不走到；`next_tech_step` 本身**没有阈值参数**，只按 `TECH_LADDER` 表序 + 门控推进（`src/minecraft_mind.rs:359`）。所以「utility 权重 / goal 阈值」在 checkpoint SCORE 上无梯度，「tech 触发条件」现在根本不存在、需要先新增结构。
- 承重杀线：进化前必须过**对象存在性门**——逐参数敏感性扫描（每参数变异、≥20 seed、报效应量）；无任一参数对 fitness 有可重复非平效应（如 Cohen's d > 0.8，且 CI 不跨零）→ 直接 FAIL。此门不过，禁止进入「进化」。

**3. 内环 RSI vs 外环遗传**
- 结论：外环遗传式更可证伪、更诚实，应叫「我进化脑」而非「脑自身进化」；内环更贴字面但自指风险未化解。内环 proper 化的最低要求：**提案者与裁决者不得共享同一 fitness 信号**（verifier 用 held-out seed / 独立量），且变异空间预注册；否则内环只是「把外部优化器搬进脑壳」的装饰。
- 承重杀线：选内环必须预注册 (a) proposer 不可见 verifier 分数来源、(b) 冻结参数空间；缺 (a) → FAIL。选外环则不得在文档称「脑自身进化」。

**4. fitness 用哪个量**
- 结论：checkpoint SCORE 是唯一和 K3 脑通路对齐的量，但它是 0..10 离散序数且读背包（`eval/curriculum.js:7-16`、`eval/curriculum.js:19-22`），把 K1 已拒绝的拾取时序噪声重新引入；`dug/placed` 是 K1 世界状态口径（`eval/lockstep.js` 头部注释），可重复但只测「砍树/放块」，对参数进化的区分度不足。应分层报，不做加权标量：主指标=世界状态 `dug + placed` 复合（连续、可重复），次指标=checkpoint SCORE（序数、单列）。
- 承重杀线：任何「参数 A > B」结论必须过 ≥20 seed CI 且同参数同 seed 零方差；若 checkpoint SCORE 被当作唯一标量且不报身体执行噪声 → FAIL。

**5. 层B descope**
- 结论：独立 descope 标注**正确**，是整套方案最诚实的一条。防冒充做法：冻结 `McAction` 与 `TECH_LADDER`；任何「新能力」声明必须产出不在预注册集合内的行为，并命中预注册的外集 checkpoint。
- 承重杀线：层A 报告里用「发现/发明/自发新能力」描述 cp1–cp10 的攀升 → FAIL。

**6. 与「疑惑→RSI→造斧」的关系**
- 结论：内环版就是**同一个 RSI 模板换靶**——remedy 表从 `{slow_chop → craft_wooden_axe}` 换成 `{low_score → mutate_param}`，verifier 从 `avgDigMs` 换成尺子分（`eval/rsi_trigger.js:8-33` 是固定表 + 共享指标）；不是推广，除非提案生成与 verifier 被独立化。外环版是独立平行线，不能标「RSI 的推广」。
- 承重杀线：立项必须用一句话声明机制血缘；若称「从修已知问题推广到调决策参数」却仍用固定 remedy 表 + 共享 verifier → FAIL。

VERDICT=FAIL