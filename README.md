# Life · 赛博智能生命体（Rust 从零重写）

> 这是「赛博生命体」项目的**从零重写**：把 `D:\space\aimiss\inner-drive`（Node.js）
> 的既有实现，用 **Rust** 在 `D:\game\game\Life` 重新落地。
> 目标口径按 v5 重构：**会演化的代谢体 × 会思考的脑子，两者耦合**。

## 为什么从零用 Rust 重写

1. **类型与所有权**：代谢/账本/判定这类对"不可篡改、不可自批"要求极严的边界，
   用 Rust 的 `&mut` / 所有权 / 不可变默认，比 Node 的动态类型更能在**编译期**排除
   一整类"agent 手滑改到判定逻辑/账本"的错误（对应旧工程靠 sha 链 + 双审才能防的事）。
2. **单二进制 + 可复现**：verifier 与账本要跑在 agent 写域之外，Rust 编译出的单一
   受保护二进制比"受保护目录里的 .mjs 一堆文件"更容易做隔离与签名校验。
3. **可审计的不可变**：`ledger`/`verifier` 用 crate 边界 + 只暴露只读 API，把"agent 不得
   自批收入"从**流程约定**变成**编译器强制**。

## 目录

```
Life/
  docs/
    COUPLING-DESIGN.md   方案研究：代谢体×脑子 耦合架构（七性→可测构造、三闸）
    FRONTIER-SURVEY.md   联网调研：最先进赛博智能体吸收清单（主动推理/自创生/POET/…）
    RULES-v5.md          唯一规则源：改进的 T0 规则 + agent 模式规则 + 防沉底
    NORTH-STAR-v5.md     目标锚：一句话目标 + 三闸 + 三问 + 红线
  soma/    mind/    coupling/    ledger/    verifier/    evolve/
  (Rust crate 边界，见 COUPLING-DESIGN.md §9；实现随方案落地逐步建)
```

## 当前状态

- [x] 联网调研 + 吸收先进项目/思想（`FRONTIER-SURVEY.md`）
- [x] 方案研究（`COUPLING-DESIGN.md`，已回填主动推理 FEP 统一原理）
- [x] 改进 T0 规则 + agent 模式规则 + 替换判断标准 + 防沉底（`RULES-v5.md`）
- [x] 新增「选项推荐 · 双审整合」进 T0 + agent 模式 + 防沉底
- [x] 目标锚（`NORTH-STAR-v5.md`）
- [x] Rust 工具链（1.100.0，rsproxy.cn 镜像）+ 工程骨架
- [x] **第一步 `coupling`**：体→脑/脑→体两通路 + 消融开关 + 死亡边界 + FEP 回路（二路评审 FAIL→已修闭环）
- [x] **第二步 `soma`**：代谢体——死亡不可复活 + 本能不可删（下沉进 metabolize）+ 衰老死亡 + 脑可调制（二路评审 FAIL→已修）
- [x] **第三步 `ledger`**：外部可验证收入——`FoodLedger`/`FoodTap` 能力分离 + 默认 0 余额（二路评审 FAIL→已修）
- [x] **第四步 `verifier`**：ed25519 签名可验证——`Verifier`(私钥) / `CreditProof` / 账本验签，`from_seed` 仅 `#[cfg(test)]`（二路评审 FAIL→已修）
- [x] **第五步 `mind`**：真反馈 + 意图惯性——目标由体感**带滞后派生**（历史影响选择），`Recover` 语义修正（二路评审 FAIL→已修）
- [x] **第六步 `memory`**：记忆流 + 承诺记忆 + **记忆调制**（recall 进生产链路影响行为，二路评审 FAIL→已修）
- [x] **第七步 `evolve`**：自复制 + 遗传 + 真随机变异 + 比例选择 + 基因型→表型解耦（二路评审 FAIL→已修）
- [x] **第八步 共享竞争 + 记忆可遗传**：多候选竞争同一份食物池（轮转去次序偏差）+ Mind 记忆可遗传（红队自检纠正"阈值=生存闸非梯度"）
- [x] **第九步 记忆进演化循环**：`HeritableOrganism`（基因组+脑子）+ `fitness_coupled`（完整 FEP 回路）+ 语义查询 `Memory::any`（红队自检修复 recall 最近邻缺陷）
- [x] **第十步 `aesthetics`**：审美——凹效用 + 风险厌恶，冲突特征下取平衡点（非"全要"）
- [x] **第十一步 `thought`**：思想·内部内容泛化——隐状态投影到 2 独立通道，协同变化 + 泛化（**七性齐**）
- [x] **第十二步 思想进因果链**：Mind 用预测效价做目标派生（前瞻，非只看当前）
- [x] **第十三步 开放式演化·新颖度搜索**：`NoveltyArchive` 按新颖性选择、维持多样性（非单参数优化）
- [x] **第十四步 审美集成进 Mind**：风险厌恶塑形探索下界（`aesthetics` 接进回路）
- [x] **第十五步 FEP 真生成模型**：`GenerativeModel` 参数化预测 + 预测误差 + delta 规则学习（真变分推理）
- [x] **第十六步 重放防护 nonce**：`CreditProof` 加 nonce + 账本追踪已用 nonce，重放拒绝
- [x] **第十七步 QD MAP-Elites**：按行为分格、每格保留最优（发散且有用，非纯新颖度）
- [x] **第十八步 生成模型进因果链（FEP 闭环）**：Mind 用学到的生成模型做前瞻 + 预测误差驱动学习
- [x] **第十九步 POET 环境-解配对**：环境与解协同演化（环境变难、解变强），开放式演化最高形态
- [x] **第二十步 f64 定点化**：账本金额改 i128 定点整数（千分位），守恒精确成立
- [x] **第二十一步 端到端集成测试**：完整活体（soma+mind+memory+aesthetics+generative）跑 200 tick FEP 回路
- [x] **第二十二步 部署边界规格 + git 固化**：`DEPLOYMENT-BOUNDARY.md` + 首次提交 `e31fd65`
- [x] **第二十七步 四项剩余全部落实**：进程边界 + FEP 认识论 + 多维 POET + 审美 explore_cost
- [x] **第二十八步 FEP 真变分推理 + 神经网络行为表征**：高斯变分后验逼近真后验 + 前馈网络映射行为空间
- [x] **第二十九步 行为网络端到端训练 + 变分感知接进 Mind**：反向传播训练 + 递推贝叶斯去噪感知
- [x] **第三十步 均值驱动目标派生 + 行为网络接入 POET**：后验均值驱动决策 + 行为空间归档
- [x] **第三十一步 行为新颖度影响 POET 选择 + 元认知接进决策**：行为空间新颖度引导演化 + 感知不确定性调制探索
- [x] **第三十二步 认识论觅食**：探索的信息增益随不确定性放大（不确定探索收集信息、确定务实）
- [x] **第三十三步 端到端带噪声感知**：主动推理用去噪后验均值，噪声下完整活体稳态调控
- [x] **第三十四步 完整 FEP 接进回路 + 行为网络在线训练**：System 3 自由能最小化 + POET 在线学行为表征
- [x] **第三十五步 在线种群生态**：共享食物竞争、死亡驱动自然选择、在线繁殖演化（`cargo test` **95/95 绿**）
- [x] **压缩腿进真实进化（2026-11-25 续）**：认知复杂度（生成模型阶数）成为可遗传第 3 基因；实测认知成本（真实操作计数 `predict_counted`）+ 帕累托前沿选择（NSGA-II）接进 `generation_efficient`——进化在存活不退化下把 order 压到 1、实测成本降 81%，带存活可行性门 / cost-OFF 同回路对照 / 置换对照 / 灭绝返回 None。详见 `docs/DECISIONS.md` 2026-11-25。
- [x] **阿莱耶识底质（第46步）**：`src/alaya.rs` 第八识底质——24 种子（8 效价桶×3 动作）慢累积先验，`perfume` 熏习用**后果**效价作价签、`bias` 作动作先验偏置进 `act_by_free_energy`（安全门：亏空时 Explore 一票否决、bias 不复活）；子代跨代受亲代先验偏置。详见 DECISIONS 2026-11-25。
- [x] **LIF SNN 电信号（第48步）**：`src/snn.rs` LIF 神经元（泄漏积分+阈值发放+复位+不应期），`coupling.use_snn` 可选（默认关），`snn_encode` 用**首脉冲时延**做时间码编码（效价→电流→spike→幅度）。详见 DECISIONS 2026-11-25。
- [x] **Minecraft 作为生活场景（Phase 1 + Know 层）**：`src/minecraft_mind.rs`（无状态情感反射+性格塑形）+ `src/bin/mind_server.rs`（TCP IPC，心智永不离开 Rust）+ `her.js` 改心智驱动 + `src/game_knowledge.rs`（游戏常识：危险/食物/方块表，`best_food` 选最好吃的）。详见 DECISIONS 2026-11-25。
- [x] **记忆巩固（第49步）**：`src/consolidation.rs` 把「重复想起 → 升级」接到 alaya 熏习 + SNN 时间码——一条记忆被想起 → SNN 发一个脉冲（一次想起 = 一个脉冲）+ alaya 慢累积 salience（熏习）+ salience 跨阈值升 level（0=过眼就忘→3=最难忘）。**身份 vs 评价分离**：`MemoryItem` 带 `stimulus_id` 身份键 + `valence/action/next_valence` 评价元数据，同效价同动作但不同身份的刺激（摸石头≠摸树）不坍缩。`Episode` 全链加 `stimulus_id` + `Memory::recall_id`（按身份召回，无同身份返回 None 不回退）。
- [x] **身份键控联想学习（第50步）**：`src/associative.rs` 单刺激 Rescorla-Wagner——`learn(stimulus_id, outcome)` 学「是哪个刺激预测哪个后果」（`V[S] += α·(outcome−V[S])`），`salience(stimulus_id)=|V|` 是「有用度」判别量（非 |valence|+|next_valence|）。`orient(stimulus_id)` = 识别块产出 → 动作倾向（趋近/回避/中性），是身份进入**行为层**的唯一出口。身份特定判别放这里，`alaya` 保持低维压缩身份无关（分工，非缺陷）。反转测试杀「摸石头=摸树」坍缩。详见 DECISIONS 2026-11-25。
- [x] **Minecraft 桥接身份（第51步）**：`Observation` 加 `stimulus_id`；`decide_oriented(obs, assoc)` 基础反射 + 身份联想（学到的危险刺激→无可见威胁也逃）；`mind_server` 持久 `Associative`（outcome 学习 + orient 决策）；`her.js` 送 `stimulus_id` + `outcome`（wellbeing 差分粗糙后果代理）。详见 DECISIONS 2026-11-25。
- [x] **一条线 pipeline（第52步）**：`src/pipeline.rs` 把所有模块串成一条**闭环** step——识别(orient)→调制动作(action_override)→FEP 回路(soma+mind+memory+alaya, use_full_fep+λ=2)→associative.learn(关联)→consolidator.recall(巩固+SNN)→orient(识别产出)。**学习喂回决策**（学到的危险→保守、alaya bias 进决策、evolve 的 genome+fitness+reproduce 接进线）。测试 3 条：全模块同 step 驱动 / 危险 override 动作 / 可繁殖可评估。详见 DECISIONS 2026-11-25。
- [x] **方向 1–6 功能耦合（第53步）**：`Pipeline` 重构为一条线同时驱动 6 方向——`brain: SharedBrain`（方向2）+ `explorer: AdaptiveExplorer`（方向5）；`step()` 接线方向 6 泛化（`orient_generalized`）+ 方向 5 探索门控 + 方向 4 Baldwin（use_full_fep）+ 方向 1/2 喂共享脑。集成测试 `all_six_directions_coupled_in_one_line`。**6 方向核心骨架全闭环**。详见 PROJECT-DIRECTIONS.md。

当前 `cargo test` **230 测试 0 失败**（216 单元 + 14 集成 + 1 ignored bench）

## 里程碑

**赛博智能生命体 Rust 从零重写已达成完整、可验证、版本化里程碑**——十五模块 + 集成测试，95 测试全绿，
覆盖七性 + FEP 完整闭环（真变分推理 + 变分感知 + 后验均值 + 元认知 + 认识论觅食 + 能量安全门 + 三系统动作选择）+
演化（四形态 + 多维 POET + 行为表征训练 + **在线种群生态**）+ 安全 + 带噪声端到端活体。
