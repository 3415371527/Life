审计完成。我按实际代码逐条对账（不是按你给的“项目现状”）。结论如下。

**总评（先给结论）**

运行时真正在跑的“脑”不是自述的 FEP 核心：`soma`/`mind`/`coupling`/`Pipeline` 只在 `cargo test` 和 `evolve` 的离线 fitness 里执行，两个身体（`sim.rs` 与 `her.js`）实际只调用 `minecraft_mind` 的无状态反射 + `SharedBrain` 联想。这是全局性的“根本没接”，下面各项都围绕它展开。

**1. 链路不完善**

- 会话内容→记忆→决策：**根本没接（只接了个 ±1 成败位）**。MC 聊天命令只把 `ok ? 1 : -1` 存进 `pendingCommandOutcome`（`minecraft/bot/her.js:282`），下一帧当 `stimulus_id=200` 喂给 `mind_server` 的 `brain.learn`（`src/bin/mind_server.rs:55`）。命令的实际语义文本进了 `chat-history.json`，从不喂脑；观测站 LLM 对话也只进 `shiguang` 记忆、只回喂 LLM 提示词，不进 Rust 脑。**只有“命令成功/失败”这个 1 bit 进了决策，内容链断。**
- 情绪→行动效用：**MC 侧接了，2D 侧半闭环**。`utility_decide` 确实读 `resp.fear/resp.valence`（`src/minecraft_mind.rs:209-212`），MC 动作是真由情绪调制。2D 侧 `decide(&obs).valence` 只缓慢推 `self.valence`，而 E7 只用它改移动速度（`web/desktop/src/sim.rs:636`），**不参与目标选择**（目标仍由 `hunger/thirst/cold` 阈值决定）。
- 死亡→代际传承：**2D 半闭环，MC 根本没接**。2D `energy≤0`→`respawn`（`sim.rs:742-743`）保留 `brain/genome/generation` 并喂 −1 死亡经验（`sim.rs:758+`），但只喂本地脑和 `mind_server` 的 associative。`generation_efficient` 只演化 `Genome`，**根本不读 `brain.alaya`**（`src/evolve.rs:542`），所以“学习→alaya→下一代”在 2D 进化循环里没接；MC 死亡只自动重生（`her.js` death 处理），不喂脑、不改 genome。
- 材料链→蓝图：**半闭环**。`gatherMaterials` 只砍树/合成木板/挖圆石，玻璃/床/熔炉/台阶标“预置”，`buildBlueprint` 缺料直接 `continue`（`her.js:164-190,218-250`）。木/石闭了，玻璃/床/熔炉开放。
- 2D↔MC 状态共享：**单向且只有 associative**。2D `feed_brain` push `{stimulus_id,outcome}` 到 `mind_server.learn`（`sim.rs:506-521`），MC 读 `decide_oriented` 的 associative；但 2D 的 `read_orient` 只读本地 `self.brain`（`sim.rs:525-528`），**从不读 mind_server**。MC 学到的东西 2D 看不见；`alaya/consolidation` 两身体都不通过 mind_server 共享（服务端只用 `learn` 不用 `feed`）。
- alaya→决策：**运行时根本没接**。`expected_free_energy` 里确实有 alaya bias（`src/mind.rs:319-324`），但只在测试/离线进化执行；MC 用 `decide_oriented`（无状态，不读 alaya），2D 决策也不读 alaya。
- 第七识/自我清单暴露：**根本没接**。`mind_server.rs:67-75` 把 `self_list` 附进响应，但它读 `consolidator.alaya`，而服务端从不 `feed`，alaya 恒零 → 清单恒空；且 `her.js` 从不读 `resp.self_list`。两头都是死的。

**2. 参数/数值机制没耦合打通**

- **四套尺度各自为政**：soma 能量 0..200 / SETPOINT 100（`src/soma.rs`）vs 2D 能量 0..~20（初始 8.0、食物 +2.0、移动 −0.004，`sim.rs:132,238,619`）vs MC 食物条 0..20（`her.js:784,788`）vs valence −1..1。2D 的“energy”和 soma 的“energy”零关系；MC food 也从不回写 soma 能量。
- **food<6 硬阈值 vs soma 本能阈值**：`utility_decide` 写死 `obs.food < 6.0`（`src/minecraft_mind.rs:225`），而 soma 有 `STARVATION_INSTINCT_THRESHOLD=25`、`RECOVER_VALENCE_FLOOR=-40`。food=6 恰好经 `denormalize_valence` 对应 −40，但代码没从常量推导，等于两套权威并置。
- **三套仲裁并存**：`drives.rs::arbitrate`（energy/hunger/thirst/cold argmax）vs `minecraft_mind::utility_decide`（goal 内 argmax）vs `mind::act_by_free_energy`（min G）。运行时只有 `utility_decide` 被用；`arbitrate` 和 `act_by_free_energy` 都没进两个身体。
- **归一化不是单一权威**：`normalize_valence/denormalize_valence`（`soma.rs`）注释自称“唯一权威”，但 2D/MC 的 valence 由 `minecraft_mind` 里 `(food-10)/10 − thirst*1.3 − cold*1.1` 硬编码（`src/minecraft_mind.rs:296`），绕过了 soma 的权威；往返变换只是数字缩放，没有统一能量源。
- 需要统一：以 soma 能量 + `normalize_valence` 为唯一权威，2D energy 与 MC food 折算到同一能量/valence 轴；`food` 阈值由 `RECOVER_VALENCE_FLOOR` 推导；仲裁只保留一个入口（FEP 为权威，arbitrate/utility 作下游分解）。

**3. 工作遗漏**

- 完整 FEP 脑没进运行时：`soma/mind/coupling/Pipeline` 只活在测试与 `evolve` fitness 里，两个身体不建 `Mind` 实例、不跑 `derive_goal/act_by_free_energy`（`src/minecraft_mind.rs:5-7` 自认）。这是最大的“该做没做”。
- 第七识/自我清单：恒空、无人消费（见上）。
- 种植原语只有收割没有播种：`farmOnce` 只 `dig` 成熟作物（`her.js:1088`），没有播种/耕地；`Observation` 也没有 seed/farmland 字段。
- 玻璃烧制没做：蓝图里玻璃标“预置”并跳过（`her.js:163,183`），无 sand→glass 烧制链；熔炉/床/台阶同理缺料跳过。
- 剪羊毛/挤奶半成品：`shearSheep/milkCow` 存在（`her.js:1110,1125`），但剪子/桶需要铁、铁不在材料链里，缺工具时等于空操作。
- 进化 fitness 恒 100：`evolve_step` 用 `food_supply=200, max_ticks=100`（`sim.rs:533-536`），所有候选都满存活 → 存活维饱和，选择退化成只按认知成本排序（`src/evolve.rs:553`）；`metabolism_decay`/`instinct_threshold` 基因无选择压。
- 跨身体 alaya 共享没做：服务端只用 `learn`（只写 associative），`feed/consolidation/alaya` 全不走（`src/bin/mind_server.rs:55-58`）。
- 2D energy 与 MC food 没真正挂钩：二者互不读写，只有 hunger 在 MC 内部挂食物条。

**4. 推进优先级（最高上限 + 真耦合 + 可实现）**

1. **把 FEP 脑接进两个身体的运行时决策**。收益最高：现在“一个脑子”是空的，soma/mind/coupling 全是死代码。最小改动是让 `mind_server` 持有并调用 `Pipeline`/`Mind`（或 `act_by_free_energy`）产出动作，2D `sim.rs` 也走同一入口，取代无状态 `minecraft_mind::decide` 做最终仲裁。这是其余一切链路成立的前提。
2. **统一能量/valence 单一权威并打通 2D↔MC 能量**。把 2D energy 与 MC food 都折算到 soma 能量轴（0..200，SETPOINT=100），让 `food<6` 阈值由 `RECOVER_VALENCE_FLOOR` 推导，`arbitrate/utility` 收编为 FEP 的下游。不做这步，第 1 步接上了也是三套尺度打架。
3. **让 mind_server 走 `SharedBrain::feed` 而非 `learn`，并让双方读同一个脑**。把 consolidation→alaya→self_list 真正接通，同时让 2D `read_orient` 读服务端共享脑（解决单向共享）。这样“跨身体 alaya 共享 + 第七识暴露 + 死亡经验跨体传承”三件事一起闭环，改动集中在 `mind_server` 与 `sim.rs` 的 feed/read 两处。

**其余（材料链补玻璃/床/熔炉、种植播种、进化 fitness 去饱和）放第二梯队**：它们都是“身体技能/进化质量”，不先解决 1–3 就只是继续在断链上堆原语。

VERDICT=FAIL