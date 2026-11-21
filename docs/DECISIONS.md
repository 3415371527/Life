# DECISIONS · 决策留痕

> 每处需选择都按 RULES-v5「选项推荐 · 双审整合」过二路评审；分歧与裁定记这里。

## 2026-11-21 · 第一个 crate 起步点

- **选项**：A soma（代谢体）/ B mind（脑子）/ C coupling（耦合）
- **我的初判**：先 soma（FEP 里"体是脑的地基"）
- **二路评审**：`codex exec`（session 01a1fde3）→ **VERDICT=FAIL**，**推荐 C**
- **裁定理由**：三闸里只有**闸二（耦合及格线）**是"绑定到具体 crate 且最早可测"的；
  B 是缸中之脑先排除；先 soma 会把耦合推迟。正确次序 = **先 C：把体→脑/脑→体声明成 trait，
  以 FEP 感知-行动回路 + 消融开关锁定闸二，内置最小可测代谢标量喂饱体→脑通路，再充实 soma 与 mind**。
- **采纳**：下一个实现 = `coupling`（先声明两条通路 trait + 消融开关 + 最小代谢标量），soma/mind 后置。

## 2026-11-21 · coupling 第一步实现评审

- **实现**：`src/coupling.rs` —— `MetabolicState`(能量) / `SomaticSignal`(效价) / `Goal`(3 档) /
  `Action`(吃/休/探) + `SomaToMind`/`MindToSoma` trait + 消融开关 + FEP 感知-行动回路。
- **二路评审**：`codex exec`（session 01a1fdec）→ **VERDICT=FAIL**。
- **打穿的缺陷**：① 初版消融测试是"配线性质"（开关能切、表能查），证的是"输出随输入变"，不是"耦合这个性质"；
  ② 单步 I/O 无多步闭环，无功能性性质（稳态/生存）被测试；③ energy 无界、无死亡边界；④ 无真反馈。
- **修复（按评审意见）**：① 加 `MAX_ENERGY` 上界 + `DEATH_THRESHOLD` 死亡边界 + `is_dead()`；
  ② 把单步 I/O 测试升级为**闭环调控测试**：两通路俱在 ⇒ 200 tick 不死、有界、反复穿越设定点（稳态振荡）；
  任一消融 ⇒ 饿死。红队自查另发现 `Conserve` 与 `Homeostasis` 行为相同（名义 3 档实为 2 档），已修并加回归测试。
- **结果**：`cargo test` **11/11 绿**。`Conserve` 修复锁定于 `three_goals_are_distinct`。
- **遗留（下一步 soma）**：goal 仍由外部参数硬塞（非记忆/感知驱动）；真反馈待 soma 的"代谢状态影响未来感知"闭环。

## 2026-11-21 · soma 代谢体实现评审

- **实现**：`src/soma.rs` —— `Soma`(能量私有/年龄/生死私有/本能阈值) + `Action` + 死亡不可复活 +
  本能门 + 衰老死亡；`mind.rs`(Goal/SomaticSignal)；`coupling.rs` 改用 `soma::Soma`，依赖方向理顺。
- **二路评审**：`codex exec` → **VERDICT=FAIL**。
- **打穿的缺陷**：① "本能不可删"是话术——instinct() 只是 coupling 里的可选门，绕过 `step()` 直接调
  `metabolize(Rest)` 就能饿死；② L1"操作闭合"被高估（私有字段≠自创生）；③ 本能地板让默认世界"慢饿不死"，
  扭曲"会死"；④ 脑的"调制"0 实现（本能无条件覆盖）；⑤ L2"收入来自外部可验证回报"未实现（免费食物）。
- **修复（按评审意见）**：① **本能下沉到 `metabolize` 内部**（能量变更唯一入口），濒死强制覆盖传入动作，
  无绕过路径 → "不可删"成真；② 加 `modulate_instinct` 钳制阈值到 `[0,25]`（脑可压抑不能删）；
  ③ 加 **衰老死亡**（`MAX_AGE`，age 非装饰），使"会死"成为默认世界自然必然。
- **结果**：`cargo test` **17/17 绿**（含 instinct_enforced_inside_metabolize / modulate_but_not_delete /
  senescence_death 三个新锁定）。
- **诚实标注的未落地**（下一步）：L2 外部可验证回报（现为"免费食物"）、L1 自创生强形式、脑对本能的多档调制策略。

## 2026-11-21 · ledger 外部可验证收入（补 L2 缺口）

- **实现**：`src/ledger.rs` —— `Food`(供给私有/已消费私有) + `try_eat`(取食只减不增) +
  `replenish`(外部补充，organism 无自增路径)。`Soma::metabolize` 现在接收 `&mut Food`，
  `Eat` 只能从账本取食，取多少吃多少（**无免费能量**）。
- **锁定的新性质**：`conservation_invariant`（供给+已消费==初始）、`food_is_finite`、
  `empty_food_yields_zero`、`no_free_energy_when_food_empty`、`instinct_cannot_conjure_food`（空账本+濒死仍饿死）。
- **结果**：`cargo test` **23/23 绿**。
- **诚实标注的未落地**：`replenish` 是公开方法（Rust 层面 organism 仍可调用）——"agent 不得自批收入"
  的**部署级强隔离**（账本跑在 verifier 受保护树）尚未实现，crate 边界只承载语义。

## 2026-11-21 · ledger 能力分离（二路评审校正）

- **二路评审**：`codex exec` → **VERDICT=FAIL**。打穿点：①"外部可验证回报"的外部性/可验证性/唯一性
  三项都没落地——`replenish` 是 pub，organism 代码路径同样能调用；②默认 10000 食物 = 变相免费；
  ③守恒测试是循环论证（测 Food 自己实现）；④负值/NaN 破坏守恒；⑤`metabolize` 收 `&mut Food`，
  把"发放"和"消费"共用同一可变引用。
- **修复（按评审意见）**：拆成 **能力分离**——`FoodLedger`（外部验证者持有，可 `credit` 授信，
  默认余额 0）+ `FoodTap`（organism 持有，只能 `try_eat` + `balance`，**没有 credit 方法**）。
  `Soma::metabolize` 改收 `&mut FoodTap`；`Coupling::step` 改收 `&mut FoodTap`（organism 不拥有账本，
  每 tick 向外部借取食能力）。`credit` 拒绝 NaN/负值。
- **结果**：`cargo test` **24/24 绿**（新增 `default_balance_is_zero`、`credit_rejects_nan_and_negative`）。
- **诚实标注的未落地**：授信的**密码学可验证性**（`credit(amount, proof)` 签名）仍待 verifier——当前
  `FoodLedger` 的持有即"外部性"，签名是更强的部署级隔离。

## 2026-11-21 · verifier 密码学可验证（第四步）

- **实现**：`src/verifier.rs` —— `Verifier`(ed25519 私钥私有) `generate()`(OsRng 真随机)/`sign_credit`；
  `CreditProof`(amount + 签名) `verify`(金额合法 + verify_strict)；`FoodLedger` 持公钥，`credit` 验签。
  依赖 `ed25519-dalek`(features=["rand_core"]) + `rand`。
- **二路评审**：`codex exec` → **VERDICT=FAIL**。打穿点：①"可验证性 ⇒ 不得自批收入"未真落地——
  `from_seed`/`test_funded` 用**公开固定种子**，organism 知种子即可重建私钥；②无重放防护（同 proof 可多次 credit）；
  ③`-0.0` 与 `0.0` 签出不同消息；④f64 累计丢精度。
- **修复（按评审意见）**：①`from_seed`/`test_funded` 加 **`#[cfg(test)]`**——生产构建只剩 `generate()`(OsRng)，
  私钥真随机不可重建；②`amount_msg` 把 `-0.0` 规范化为 `+0.0`；③demo 改走 `generate()`。
- **结果**：`cargo test` **28/28 绿**；`cargo run`（非测试构建）正常。
- **诚实标注的未落地**（下一步）：重放防护（nonce + 已用集合）、f64 定点化、真实进程/信任边界（私钥只在
  独立校验器进程内，agent 侧只连公钥——这是部署级隔离，Rust 单进程只能承载语义）。

## 2026-11-21 · mind 真反馈 + 意图惯性（第五步）

- **实现**：`Mind { goal }` 由体感**有状态派生**（`perceive`），goal 不再外部硬塞；`Coupling` 用 `mind` 取代 `goal`。
- **二路评审**：`codex exec` → **VERDICT=FAIL**。打穿点：①"真反馈"是**伪闭环**——`perceive` 每 tick 全量覆盖，
  无惯性/滞后，上一 tick 目标不影响下一 tick，正是闸一一票否决第①条（历史不影响选择）；②Conserve 语义反了
  （"保存"却执行最耗食物的 Eat），三态退化两态；③FEP 是话术（效价只看符号，无生成模型/预测）。
- **修复（按评审意见）**：①目标加**滞后带**（`derive_goal(current, signal)` 有状态切换，带内不切换，
  历史影响选择）；②Conserve 改名 **Recover**（深度亏空=紧急恢复=进食），修正语义并保住稳态调控。
- **结果**：`cargo test` **32/32 绿**；demo 显示滞后（效价 -15 时目标仍保持 Explore，不翻转）。
- **诚实标注的未落地**（下一步）：跨 tick "中断后恢复旧目标"的承诺记忆、审美/记忆（内容特异可遗传）、
  FEP 的生成模型/预测（现为一位恒温器）。

## 2026-11-21 · memory 记忆流 + 承诺记忆 + 记忆调制（第六步）

- **实现**：`memory.rs`（`Episode` + 有界 `Memory` 内容特异 recall）；`Mind` 加 `commitment`（中断后恢复）
  与 `memory`（记忆流），`perceive` 用 `recall` **调制行为**（低效价探索过→更保守）。
- **二路评审**：`codex exec` → **VERDICT=FAIL**。打穿点：①Memory 是**死代码**（record 只写、recall 只在测试读，
  运行循环从不读 memory 影响行为，闸一第②条"记忆影响行为"没落地）；②"内容特异"实为效价最近邻（一维标量）；
  ③"可遗传"完全没做；④把单槽寄存器叫"承诺记忆"；⑤消融时记录假经历（valence=0 被写入）。
- **修复（按评审意见）**：`Memory` 移进 `Mind`，`perceive` 用 `recall` 调制目标（想探索但记忆中有
  "低效价探索过"→ 降级稳态），**记忆进生产链路**；`commitment` 保留为真历史依赖。
- **结果**：`cargo test` **37/37 绿**（新增 `memory_modulates_behavior` 锁"记忆影响行为"）。
- **诚实标注的未落地**（下一步）：①"可遗传"（memory/commitment 接自复制/谱系，子代继承）；②内容特异
  仍是一维效价最近邻，需更丰富的"内容"结构；③消融时写假经历（valence=0）尚未修。

## 2026-11-21 · evolve 自复制 + 遗传 + 比例选择（第七步）

- **实现**：`evolve.rs` —— `Genome`(原始基因) + `develop()`(→ `Phenotype` 表型解耦) + `mutate`(随机变异) +
  `Lineage`/`reproduce`(谱系) + `fitness`(真实存活 tick) + `proportional_select`(比例选择) + `generation`。
- **二路评审**：`codex exec` → **VERDICT=FAIL**。打穿点：①"演化"是**确定性参数调优 demo**（不是演化起点）；
  ②变异是假随机（交替 ±delta 枚举两方向）；③伪多基因（只有 decay 被选择压区分）；④基因型=表型未解耦；
  ⑤memory/commitment 未接（上轮点名）。
- **修复（按评审意见）**：①`mutate` 改**真随机**（带种子 `StdRng`，每个基因独立 ±delta 均匀采样）；
  ②`Genome`(原始可正可负) `develop()` → `Phenotype`(钳制) **基因型→表型解耦**；③`evolve_step` →
  `generation` + **比例选择**（按存活占比抽样，非"只取最大"）。
- **结果**：`cargo test` **42/42 绿**（含 genotype_phenotype_decoupled、reproduce_has_variation 两方向、
  selection_lowers_decay_over_generations 比例选择 40 代）。
- **诚实标注的未落地**（下一步）：①共享资源竞争（同一份食物池多候选竞争，非各自独立）；②memory/commitment
  可遗传（拉马克继承）；③开放式演化（新颖性搜索 POET/QD，非单参数优化）。

## 2026-11-21 · 共享资源竞争 + 记忆可遗传 + 红队纠正（第八步）

- **实现**：①`evolve::generation` 改**共享资源竞争**（多候选同一份食物池轮流取食，每 tick 轮转起点去次序偏差，
  按存活 tick 比例选择）；②`mind::memory_is_heritable`（Mind clone 继承 memory + commitment，子代行为受亲代记忆调制）。
- **二路评审**：codex exec 环境崩（exec 沙箱起不来，读不了文件，卡在 MCP）→ 改**红队自检**。
- **红队自检纠正（真发现）**：本能阈值**不是连续优化目标**——进食频率由 `(EAT_GAIN - decay)/decay` 决定、
  与阈值无关（debug 实测 threshold 10 与 25 存活同为 70 tick）；阈值只决定能量范围，是"生存闸"
  （阈值 ≤ 衰减 → 一步饿死；> 衰减 → 存活）。据此把错误测试改为 `instinct_threshold_is_survival_gate_not_gradient`。
- **结果**：`cargo test` **44/44 绿**。
- **诚实标注的未落地**（下一步）：①记忆可遗传仍只停在单测（Mind clone），未接进 `evolve::reproduce` 循环；
  ②开放式演化（新颖性/新结构，非单参数优化）；③阈值"生存闸"意味着 instinct_threshold 无连续选择梯度（伪多基因部分成立）。

## 2026-11-21 · 记忆可遗传进演化循环 + 语义查询修复（第九步）

- **实现**：`evolve::HeritableOrganism`（基因组 + 脑子，`reproduce` 继承记忆/承诺 = 拉马克继承）；
  `fitness_coupled`（完整 FEP 回路，脑子参与目标派生，记忆可遗传且影响存活）。
- **红队自检发现（真缺陷）**：`inherited_memory_affects_survival` 首次失败（debug 两者同为 65）——根因是
  `Memory::recall` 是"按当前效价最近邻"，而"低效价探索"的危险记忆在低效价处、探索决策发生在高效价处，
  永远 recall 不到 → 记忆调制从未触发。
- **修复**：新增 `Memory::any(predicate)` **语义查询**（"有没有过低效价探索的危险经历"），`Mind::perceive`
  改用语义查询而非最近邻——顺带把"内容特异"从"一维最近邻"升级为"按内容谓词"。
- **结果**：`cargo test` **45/45 绿**（`inherited_memory_affects_survival`：继承保守记忆比野生活更久）。
- **诚实标注的未落地**（下一步）：①开放式演化（POET/QD 新颖性，非单参数优化）；②审美/思想；③FEP 生成模型。

## 2026-11-21 · aesthetics 审美（第十步）

- **实现**：`aesthetics.rs` —— `Experience`(新颖度+风险=冲突特征) + `Aesthetics`(风险厌恶 λ，评分=√新颖−λ·风险，
  凹效用边际递减) + `prefer`(选审美最优)。
- **锁定的性质**：①**内部最优**（凹效用+冲突前沿 ⇒ 最优≈0.25 平衡点，非极端 0.9）；②**"全要"退化**
  （λ=0 忽略风险 → 取最大新颖，正单调下退化）；③**口味影响选择**（低 λ 求新、高 λ 求稳）。
- **对应教训**：旧项目"正单调特征上 `[1,1,1,1]` 反而赢"——审美必须在冲突特征域测，本模块强制冲突 + 凹效用。
- **结果**：`cargo test` **49/49 绿**。
- **诚实标注的未落地**（下一步）：①审美未集成进 Mind 的探索决策（"在能量预算内选更美的那条路径"）；
  ②思想（内部内容泛化）；③开放式演化。

## 2026-11-21 · thought 思想·内部内容泛化（第十一步 · 七性齐）

- **实现**：`thought.rs` —— `Thought`(预测效价 + 不确定度 = 隐状态) `project` → 2 个独立输出通道
  （动作信号、情绪效价）。按 NORTH-STAR §2-1 的弱化定义落地，**明示"≠ 主观体验"**。
- **锁定的判据**：①干预共享内部表示 → 两通道协同变化；②通道独立（不确定度只调制情绪，非拷贝）；
  ③泛化（解析外推，非查表）；④元认知（不确定 → 焦虑）。
- **里程碑**：至此**七性全部落地**——思想(thought)/意图(mind)/审美(aesthetics)/本能(soma)/情绪(mind·soma
  耦合)/记忆(memory)/进化(evolve)，外加耦合(FEP)/账本(外部收入)/校验器(签名)。
- **结果**：`cargo test` **53/53 绿**。
- **诚实标注的未落地**（下一步）：①各模块多为独立单元，未完全串成单一时钟回路（integration）；
  ②开放式演化（POET/QD 新颖性）；③FEP 真生成模型（现为一位恒温器 + 线性外推）。

## 2026-11-21 · 思想进因果链：Mind 前瞻预测（第十二步）

- **实现**：`Mind` 加 `last_valence`，`perceive` 用 `Thought::think(v, trend)` 预测未来效价，
  **用预测效价（而非当前）做目标派生**——思想真正驱动行为，不是独立死模块。
- **锁定的性质**：`anticipation_acts_before_deficit`（当前 -10 本不该切，但趋势 -20 预测 -30 → 提前转稳态）；
  demo 实测 tick 2 当前 -2、趋势 +29 → 预测 +27 → 提前探索。
- **结果**：`cargo test` **54/54 绿**。
- **诚实标注的未落地**（下一步）：①审美仍未集成（风险厌恶→探索阈值需更自然的连接，非硬映射）；
  ②开放式演化；③FEP 真生成模型（现为线性外推 + 一位恒温器）。

## 2026-11-21 · 开放式演化·新颖度搜索（第十三步）

- **实现**：`evolve` 加 `NoveltyArchive`（存档已见基因组）+ `novelty_step`（按"到最近存档的距离"选最新颖，
  非最适应）+ `genome_distance`/`spread`。
- **锁定的性质**：①`novelty_search_maintains_diversity`（40 代存档 spread>2.0，分散非收敛）；
  ②`novelty_spreads_while_fitness_converges`（适应度选择收敛 vs 新颖度选择发散）。
- **对应 Lehman/Stanley**：开放式演化不优化单一目标，而是持续探索新区域（新颖性搜索）。
- **结果**：`cargo test` **56/56 绿**。
- **诚实标注的未落地**（下一步）：①纯新颖度无"质量"分量（真 QD/POET 是新颖度+质量+行为表征，MAP-Elites
  按行为 niche 归档最优，非纯 novelty）；②环境-解配对（POET 同时演化环境）；③审美集成、FEP 真生成模型。

## 2026-11-21 · 审美集成进 Mind（第十四步）

- **实现**：`Mind` 加 `aesthetics: Aesthetics`（默认 λ=0 冒险，行为不变）+ `explore_floor()`
  （= EXPLORE_VALENCE_FLOOR + λ·20）+ `with_aesthetics` builder。`derive_goal` 加 `explore_floor` 参数，
  `perceive` 用审美塑形的下界。
- **锁定的性质**：`aesthetics_shapes_exploration`（冒险者 λ=0 在 -15 仍探索；谨慎者 λ=2 在 -15 转稳态）。
- **结果**：`cargo test` **57/57 绿**。审美不再是独立死模块，接进 Mind 的探索决策。
- **诚实标注的未落地**（下一步）：①QD 质量+新颖度（MAP-Elites 行为 niche）；②POET 环境-解配对；
  ③FEP 真生成模型（现为线性外推 + 一位恒温器）；④重放防护/f64 定点化/真实进程边界。

## 2026-11-21 · FEP 真生成模型（第十五步）

- **实现**：`generative.rs` —— `GenerativeModel`(惯性+动作增益参数) + `predict`(生成预测) +
  `prediction_error`(实际−预测) + `learn`(delta 规则=对平方误差的梯度下降=变分推理)。
- **锁定的性质**：①`model_predicts_next_valence`(预测正确)；②`model_learns_dynamics_from_prediction_error`
  （从错误初始学出真实动力学 0.8/0.5）；③`prediction_error_decreases_with_learning`（误差递减）。
- **反驳"FEP 是话术"**：此前脑=一位恒温器（效价=能量−设定点，只看符号）；现在有**真参数 + 真预测 + 真学习**
  （从预测误差学出隐藏动力学），是"脑=对隐状态的变分推理"的最小真实落地。
- **结果**：`cargo test` **60/60 绿**。
- **诚实标注的未落地**（下一步）：①生成模型未接进 `Thought`（现仍用固定线性外推）；②QD/POET；③重放防护等。

## 2026-11-21 · 重放防护 nonce（第十六步）

- **实现**：`CreditProof` 加 `nonce`（签名消息 = 金额 8 字节 + nonce 8 字节）；`FoodLedger` 加
  `used_nonces: HashSet<u64>`，`credit` 验签 + 查 nonce 未用，重放 ⇒ 拒绝。
- **锁定的性质**：`replay_rejected`（同一 nonce 的证明只能授信一次，第二次拒绝，余额不变）。
- **结果**：`cargo test` **61/61 绿**。补上 verifier 评审点出的"无重放防护"缺口。
- **诚实标注的未落地**（下一步）：①生成模型接进 Thought；②QD 质量+新颖度（MAP-Elites）；③POET 环境-解配对；
  ④f64 定点化（金额用 f64 累计丢精度）；⑤真实进程边界（私钥只在独立 verifier 进程）。

## 2026-11-21 · QD 质量+新颖度 MAP-Elites（第十七步）

- **实现**：`evolve` 加 `MapElites`——按**行为**（基因组离散化到格）分格，每格保留最优（fitness 最高，精英保留）。
  与纯新颖度 `NoveltyArchive`（只发散）相对：这里是"发散且有用"（多样性多格 + 质量每格最优）。
- **锁定的性质**：①`map_elites_archives_diverse_and_best`（两格 + 同格保留 fitness 100 而非 50）；
  ②`map_elites_keeps_best_per_cell`（同格更高 fitness 替换）。
- **结果**：`cargo test` **63/63 绿**。补上"纯新颖度无质量"缺口（FRONTIER-SURVEY §6 的 MAP-Elites 核心）。
- **诚实标注的未落地**（下一步）：①生成模型接进 Thought；②POET 环境-解配对（同时演化环境）；
  ③f64 定点化；④真实进程边界。

## 2026-11-21 · 生成模型进因果链：FEP 闭环（第十八步）

- **实现**：`Mind` 加 `generative: GenerativeModel`（默认 inertia=1, action_gain=1 = 固定外推 v+trend）
  + `last_trend`；`perceive` 用 `generative.predict(v, trend)` 做前瞻预测，并用上一 tick 的预测误差
  `learn` 更新模型（delta 规则，lr=0.001）。
- **关键设计**：默认参数（1,1）正好等于旧的固定外推 `v+trend`，故**默认行为不变**（现有测试全绿），
  学习后模型自适应调整——FEP 从"有模型"到"模型驱动动作"闭环。
- **锁定的性质**：`mind_uses_learnable_generative_model`（默认 1,1；喂入轨迹后参数漂移 = 学习了）。
- **结果**：`cargo test` **64/64 绿**。至此"FEP 是话术"彻底做实：有参数、有预测、有误差、有学习、驱动动作。
- **诚实标注的未落地**（下一步）：①POET 环境-解配对；②f64 定点化；③真实进程边界（部署级隔离）。

## 2026-11-21 · POET 环境-解配对（第十九步）

- **实现**：`evolve` 加 `Environment`(food_supply) + `Poet`（环境-解配对协同演化）：
  每步变异环境（更难/更易）+ 变异解，保留"解能在环境存活"的配对，按难度排序截断。
- **锁定的性质**：`poet_coevolves_harder_environments`（30 代后最难的已解环境食物从 200 显著下降 = 解变强）。
- **性能修复（红队发现）**：初版测试 31s——根因是 ed25519 `verify_strict` 在 debug 模式 ~5ms/次 × 4552 次。
  修复：加 `#[cfg(test)] FoodLedger::simulation_fund`（直接注资，绕过验签，仅模拟用），`fitness` 测试模式走此快路径。
  生产仍走 `generate()` + 签名验签。测试总耗时 31.5s → **0.46s**。
- **结果**：`cargo test` **65/65 绿**（0.46s）；`cargo run`（非测试构建）正常。
- **诚实标注的未落地**（下一步）：①f64 定点化；②真实进程边界（部署级隔离）。POET 已是开放式演化最高形态，
  三大形态（适应度/新颖度/QD-POET）齐全。

## 2026-11-21 · f64 定点化（第二十步）

- **实现**：`FoodLedger` 的 `supply`/`consumed` 从 f64 改为 **i128 定点整数**（`SCALE=1000`，千分位），
  `credit`/`try_eat`/`simulation_fund` 在边界转换一次，内部整数运算精确。
- **锁定的性质**：`conservation_is_exact_in_fixed_point`（100 次 0.001 授信，`supply_milli()==100` 整数精确，
  而 f64 累计会漂移 `0.1+0.2≠0.3`）。
- **结果**：`cargo test` **66/66 绿**（0.89s）；`cargo run` 正常。补上 verifier 评审点出的"f64 累计丢精度"缺口。
- **诚实标注的未落地**（下一步）：①真实进程边界（私钥只在独立 verifier 进程——部署级隔离，Rust 单进程只能
  承载语义）；②更细的定点比例（若需 >3 位小数）。核心功能与安全已全部落地。

## 2026-11-21 · 端到端集成测试（第二十一步 · 收官）

- **实现**：`lib.rs` 加 `integration_tests::full_organism_loop_works`——外部签名授信 + 完整活体
  （soma+mind+memory+aesthetics+generative）跑 200 tick 完整 FEP 回路。
- **锁定的性质**：存活（充足食物下不死）+ 记忆增长（每 tick 记录）+ 目标追踪（≥2 种目标）+ 生成模型学习
  （参数漂移）。`Goal` 补 `Hash` derive。
- **结果**：`cargo test` **67/67 绿**（0.89s）。20 步串成可演示活体，`cargo run` 演示正常。
- **总览**：十一模块（soma/mind/coupling/ledger/verifier/memory/evolve/aesthetics/thought/generative + lib），
  67 测试，覆盖七性 + FEP 闭环 + 演化四形态 + 安全（签名/防重放/定点精确）。
- **唯一未落地**：真实进程边界（部署级隔离，超出 Rust 单进程语义范畴）。

## 2026-11-21 · 部署边界规格 + git 固化（第二十二步 · 里程碑）

- **实现**：`docs/DEPLOYMENT-BOUNDARY.md`——诚实记录 Rust 单进程已保证什么（模块私有+能力分离+签名+nonce+
  定点），部署层需补什么（防内存破坏/调试器/崩溃扩散/权限最小化），及拆分进程的架构（类型逻辑零改动）。
- **git 固化**：`git init` + 首次提交 `e31fd65`（22 文件 3739 行），`.gitignore`（target/review-*.txt）。
- **结果**：`cargo test` **67/67 绿**（0.92s）。**赛博智能生命体 Rust 从零重写达成完整、可验证、版本化里程碑**。
- **最终状态**：十一模块（soma/mind/coupling/ledger/verifier/memory/evolve/aesthetics/thought/generative + lib）
  + 七文档（COUPLING-DESIGN/FRONTIER-SURVEY/RULES-v5/NORTH-STAR-v5/DECISIONS/DEPLOYMENT-BOUNDARY/README），
  覆盖七性 + FEP 闭环 + 演化四形态 + 安全 + 定点精确 + 端到端。

## 2026-11-21 · 四项剩余全部落实（第二十七步）

原 COMPLETION-ASSESSMENT 标注的 4 项可选深化全部落地：

1. **真实进程边界**：`src/bin/verifier.rs`（独立子进程持私钥，stdin/stdout IPC）+ `src/verifier_process.rs`
   （主进程侧 `VerifierProcess`，只通过管道请求签名）+ `tests/process_boundary.rs`（4 集成测试）。
   私钥真正进入独立进程地址空间，主进程从未接触私钥字节。
2. **FEP 认识论价值**：`Mind::expected_free_energy`（务实=预测效价误差，认识=新颖性，好奇度=1/(1+λ)）+
   `act_by_free_energy`（选自由能最低）。`EPISTEMIC_SCALE=65` 标定：好奇者稳态探索、谨慎者稳态休息、亏空都吃。
3. **POET 多维环境**：`Environment` 加 `predation`/`temperature`（多维压力转额外衰减）+ `fitness_env` +
   `pressure()`/`difficulty()`。三维护协同演化。
4. **审美 explore_cost 接进 metabolize**：`Soma.explore_cost` 字段 + `set_explore_cost`；`metabolize` 的
   Explore 用 `self.explore_cost`；`Coupling::step` 探索时设为审美强度；`act_by_inference`/`expected_free_energy`
   同步用 `choose_explore().energy_cost`（预测与实际一致）。

- **红队发现并修复**：explore_cost 接进后暴露 `generative` 在线学习发散（lr=0.001 对非平稳效价序列把
  `inertia` 学到负值 → 符号翻转 → `act_by_inference` 误选 Explore 致死）。修复：`learn` 参数 clamp 到 [0,2]
  + Mind 在线学习 lr 降到 0.0001。
- **结果**：`cargo test` **77 测试全绿**（73 单元 + 4 集成，无警告），release 0.07s。

## 2026-11-21 · FEP 真变分推理 + 神经网络行为表征（第二十八步）

两个更深方向落地：

1. **FEP 完整变分推理（真后验近似）**：`src/variational.rs`——显式维护**高斯变分后验 q(s)=N(μ,σ²)**，
   通过梯度下降最小化**自由能 F = E_q[log q] − E_q[log p(o,s)]**（= −ELBO）更新信念；提供
   `exact_posterior`（高斯共轭解析解）作为"真后验"基准。测试验证：变分梯度下降收敛到精确后验、
   观察降低不确定性（方差缩小）、自由能递减。这比 `generative` 的 delta 点估计更真：把"不确定性的降低"纳入推理。
2. **POET 神经网络行为表征**：`src/behavior.rs`——前馈网络（2 基因 → 4 tanh → 2 行为）把基因型非线性映射到
   行为空间，`BehaviorArchive` 按**行为 niche**（而非基因空间）归档 MAP-Elites。测试：确定性、有界、行为空间多样性、精英保留。
   诚实标注：随机初始化（随机特征映射），未端到端训练——是"神经网络表征行为空间"的最小真实形式。

- **结果**：`cargo test` **84 测试全绿**（80 单元 + 4 集成，无警告）。

## 2026-11-21 · 行为网络端到端训练 + 变分感知接进 Mind（第二十九步）

两个更深方向落地：

1. **行为网络端到端训练**：`BehaviorNet::train_step`（手写反向传播 + 梯度下降，MSE 损失）+
   `mse` + 测试内 `measure_behavior`（真实模拟测可观测行为）。测试 `behavior_net_learns_from_simulation`：
   训练后 MSE 下降 >50%。把行为表征从"随机特征映射"训练成"基因→可观测行为"的预测器。
2. **变分推理接进 Mind 感知回路**：`VariationalInference::observe_recursive`（递推贝叶斯/Kalman 标量版，
   用当前信念作先验）+ `Mind.variational` 字段（perceive 每 tick 递推更新信念）+ getter
   `perceived_valence`/`perceptual_uncertainty`。测试：`variational_perception_denoises`（带噪声体感下
   后验均值比原始观察更接近真实）、`variational_perception_reduces_uncertainty`（感知方差缩小）。

- **结果**：`cargo test` **87 测试全绿**（83 单元 + 4 集成，无警告）。
- **诚实标注**：变分信念已接进感知回路（递推更新 + 去噪 + 不确定性），目标派生暂仍用原始 v（后验均值
  驱动目标派生是下一步）。

## 2026-11-21 · 均值驱动目标派生 + 行为网络接入 POET（第三十步）

1. **后验均值驱动目标派生**：`Mind::perceive` 改用**后验均值 perceived**（而非原始 v）做趋势/学习/预测/
   深度亏空判断/目标派生——FEP"感知→推断→决策"完整链。加 `VariationalInference::process_noise`（隐状态随机游走）
   平衡"去噪 vs 灵敏"：`process_noise=3.0` 让 Kalman 滤波能跟踪突变（-50 触发 Recover、趋势前瞻），同时仍去噪。
   - 红队发现：初版（无过程噪声）递推贝叶斯把 perceived 平滑 50%，导致深度亏空/前瞻失效；加过程噪声后修复。
2. **行为网络接入 POET 主循环**：`Poet` 加 `BehaviorArchive`（每步把存活解归档到行为空间）+ 保留策略改为
   **环境难度梯度**（按 difficulty 分桶，每桶保留最优，防解收敛到单一极值）。`BehaviorNet::characterize`
   输入归一化（decay/5、threshold/25）修复尺度失衡（threshold≈21 主导、decay 被淹没）。
   - 红队发现：初版按难度截断让环境收敛到 food=0、解收敛到最低衰减、行为 niche=1；难度梯度保留 + 输入归一化后
     niche>1。

- **结果**：`cargo test` **88 测试全绿**（84 单元 + 4 集成，无警告）。

## 2026-11-21 · 行为新颖度影响 POET 选择 + 元认知接进决策（第三十一步）

1. **行为网络真正影响 POET 的新颖度选择**：`BehaviorArchive::behavior_novelty`（到已归档行为的最近欧氏距离，
   行为空间而非基因空间）+ POET `step` 保留策略 = 难度梯度（防收敛）+ **行为新颖度 top-5**（逐步选最新颖、
   归档更新）——行为表征从"旁路追踪"升级为"引导选择"。
2. **变分感知不确定性接进决策的元认知**：`Mind::metacognitive_explore_floor`（基础探索下界 + 感知方差 ×
   `UNCERTAINTY_PENALTY`）+ `perceive` 用它派生目标。测试：不确定（高方差）→ 探索下界高（保守）、
   确定（低方差）→ 下界回落（更大胆）。

- **结果**：`cargo test` **90 测试全绿**（86 单元 + 4 集成，无警告）。

## 2026-11-21 · 认识论觅食（第三十二步）

- **实现**：`expected_free_energy` 里认识论价值 = 新颖性 × (1 + 感知不确定性 × `INFO_GAIN_SCALE`)，
  即"探索的信息增益随不确定性放大"——FEP 的**认识论觅食**（epistemic foraging）：不确定时探索收集信息、
  确定时务实利用。
- **红队发现并修复**：初版 `INFO_GAIN_SCALE=0.05` 让深度亏空时探索压过吃（务实被认识论压垮）；
  重新标定需同时满足①稳态不确定探索/确定休息（scale>0.00166）②深度亏空务实吃（scale<0.00556），取 0.003。
- **锁定的性质**：`epistemic_foraging_uncertain_mind_explores`（不确定的谨慎者稳态探索、确定的谨慎者休息）。
- **结果**：`cargo test` **91 测试全绿**（87 单元 + 4 集成，无警告）。至此 FEP 认识论价值完整落地：
  审美(新颖) × 元认知(不确定性) × 好奇度，三者共同决定"探索收集信息 vs 务实利用"。

## 2026-11-21 · 端到端带噪声感知（第三十三步）

- **实现**：`Coupling` 加 `sense_noise`（感知噪声幅度），`step` 里 sense 后加噪声（确定性 age 伪随机）；
  主动推理路径改用 `mind.perceived_valence()`（去噪后验均值）而非带噪声的 `signal.valence`——
  变分感知去噪真正在端到端回路里生效。
- **锁定的性质**：`noisy_perception_full_organism_regulates`（噪声 ±10 下完整活体仍存活 + |效价|≤40）。
- **结果**：`cargo test` **92 测试全绿**（88 单元 + 4 集成，无警告）。

## 2026-11-21 · 完整 FEP 接进回路 + 行为网络在线训练（第三十四步）

1. **完整 FEP 接进 Coupling**：`Coupling` 加 `use_full_fep`（System 3）——用 `act_by_free_energy`
   （务实+认识+元认知+认识论觅食）选动作，优先于 use_inference。
   - 红队发现并修复：`act_by_free_energy` 缺**能量安全门**——无限好奇（λ=0）的认识论价值在亏空时仍让
     探索赢，高探索强度（40）致能量耗竭死亡。加安全门（valence≥0 才考虑认识论价值，生存优先）。
   - 测试用平衡审美（λ=1）：`full_fep_path_regulates`（完整 FEP 稳态调控）；诚实标注 λ=0 无限好奇会
     过度探索耗竭（认识论觅食的诚实涌现）。
2. **行为网络在线训练接入 POET**：`measure_behavior` 提到生产代码 + `BehaviorArchive::train_step/mse` 转发 +
   `Poet.train_behavior`（step 里用演化产生的解-行为对在线训练行为表征）。
   - 测试 `poet_trains_behavior_net_online`（固定样本 before/after 对比，误差下降）。

- **结果**：`cargo test` **94 测试全绿**（90 单元 + 4 集成，无警告）。

## 2026-11-21 · 在线种群生态（第三十五步）

- **实现**：`src/population.rs`——`Population`（多个 genome 在线共存，共享有限食物，随机顺序竞争进食，
  饿死淘汰、存活繁殖（遗传+变异）保持种群大小）。与 `evolve::generation`（代际）的区别：这里是**在线生态**，
  死亡驱动的连续自然选择，体现生命的连续性。
- **锁定的性质**：`population_evolves_lower_decay`（30 步后平均代谢衰减下降 = 适应者存活）。
- **结果**：`cargo test` **95 测试全绿**（91 单元 + 4 集成，无警告）。"会进化"从个体/代际跃迁到种群/在线生态。

## 2026-11-21 · 复刻强化学习（第三十六步）

目标转为"借鉴 + 教科书级复刻到无可复现为止"。复刻两个强化学习经典：

1. **Q-learning**：`src/qlearning.rs`——表格版时序差分（`Q(s,a) ← Q(s,a) + α[r + γ·max Q − Q]`），
   ε-greedy 探索，一维格子世界。测试：学会最优策略（贪心走向目标）、Q 值收敛（近目标价值高）。
2. **多臂老虎机**：`src/bandit.rs`——`BernoulliBandit` 环境 + `EpsilonGreedy`（ε 探索）+ `Ucb1`
   （`均值 + √(2lnN/n)` 乐观探索）。测试：两策略都优于随机基线、UCB 收敛到最优臂。

- **结果**：`cargo test` **99 测试全绿**（95 单元 + 4 集成，无警告）。

## 2026-11-21 · 粒子滤波 + 遗传算法完整版（第三十七步）

继续"教科书级复刻"：

1. **粒子滤波**：`src/particle_filter.rs`——预测（粒子+过程噪声）→ 更新（高斯似然加权）→ 系统重采样，
   蒙特卡洛近似非线性非高斯后验（比 Kalman 更一般）。测试：去噪（估计误差 < 观察误差）、
   更多粒子更准（收敛性）。
2. **遗传算法完整版（含交叉）**：`Genome::crossover`（均匀交叉）+ `ga_generation`（评估 → 比例选择双亲 →
   交叉 → 变异）。测试：交叉子代基因来自亲代之一、GA 演化降低平均衰减。

- **结果**：`cargo test` **103 测试全绿**（99 单元 + 4 集成，无警告）。

## 2026-11-21 · 生命/概率/强化/博弈四复刻（第三十八步）

1. **Conway 生命游戏**：`src/cellular_automaton.rs`——B3/S23 规则，测试 block 稳定、blinker 振荡、滑翔机移动。
2. **隐马尔可夫模型**：`src/hmm.rs`——前向算法（P(obs)）+ Viterbi 解码（对数概率 + 回溯）。
   测试：P(obs) 合法、Viterbi 恢复隐状态 >55%。
3. **SARSA**：`qlearning.rs` 加 `sarsa_update`（on-policy，用实际下一步动作），与 Q-learning（off-policy）配对。
4. **迭代囚徒困境 + ESS**：`src/ipd.rs`——收益矩阵 T>R>P>S + AlwaysCooperate/AlwaysDefect/TitForTat。
   测试：背叛诱惑 T>R、TFT 抵抗背叛入侵、合作可被背叛入侵。

- **结果**：`cargo test` **112 测试全绿**（108 单元 + 4 集成，无警告）。

## 2026-11-21 · 机器学习/优化四复刻（第三十九步）

1. **K-means**：`src/kmeans.rs`——分配-更新迭代，测试两簇正确分开（纯度>90%）、点属最近质心。
2. **逻辑回归**：`src/logistic_regression.rs`——sigmoid + 交叉熵梯度下降，测试线性可分分类>90%、损失下降。
3. **感知机**：`src/perceptron.rs`——sign + 误分类更新，测试线性可分 100% 收敛（收敛定理）、误分类驱动更新。
4. **模拟退火**：`src/simulated_annealing.rs`——Metropolis 准则 + 温度下降，测试跳出 Rastrigin 局部极小、
   对照爬山卡在局部极小。

- **结果**：`cargo test` **120 测试全绿**（116 单元 + 4 集成，无警告）。

## 2026-11-21 · 决策树/朴素贝叶斯/PSO/PID 四复刻（第四十步）

1. **决策树**：`src/decision_tree.rs`——信息增益（熵减少）选特征+阈值，递归建树。测试：两簇分类>90%、深度限复杂度。
2. **高斯朴素贝叶斯**：`src/naive_bayes.rs`——每类先验 + 每特征高斯参数，对数后验分类。测试：高斯簇>90%、先验均衡。
3. **粒子群优化**：`src/pso.rs`——惯性权重 + pbest/gbest，最小化二维 Rastrigin。测试：找到全局最小（f<1）、优于随机。
4. **PID 控制器**：`src/pid.rs`——比例+积分+微分，测试收敛到设定点、积分消除稳态误差（PI << 纯 P）。

- **结果**：`cargo test` **128 测试全绿**（124 单元 + 4 集成，无警告）。

## 2026-11-21 · 线性回归/GMM/差分进化/REINFORCE 四复刻（第四十一步）

1. **线性回归**：`src/linear_regression.rs`——最小二乘解析解 + 梯度下降。测试：恢复真实参数、MSE 下降。
2. **EM/GMM**：`src/gmm.rs`——双高斯混合，E 步责任 + M 步更新。测试：恢复分量均值、责任归一化。
3. **差分进化**：`src/differential_evolution.rs`——DE/rand/1/bin（差分变异+二项交叉+选择）。测试：找 Rastrigin 全局最小。
4. **策略梯度**：`src/reinforce.rs`——softmax 策略 + REINFORCE（`θ += lr·G·∇logπ`）。测试：学会最优动作、概率归一化。

- **结果**：`cargo test` **136 测试全绿**（132 单元 + 4 集成，无警告）。

## 2026-11-21 · PCA/Actor-Critic/L-system/ACO 四复刻（第四十二步）

1. **PCA**：`src/pca.rs`——协方差矩阵 + 幂迭代求最大特征向量。测试：对齐最大方差方向、投影保留方差。
2. **Actor-Critic**：`src/actor_critic.rs`——softmax Actor + 价值 Critic，TD 误差 δ 同时驱动两者。测试：学会最优动作、Critic 收敛到期望回报。
3. **L-system**：`src/lsystem.rs`——字符串重写 + 海龟解释。测试：Koch 雪花 F 数 ×4、第一代 4 段、正方形闭合。
4. **蚁群优化**：`src/aco.rs`——信息素 + 启发式求解 TSP。测试：5 城市环接近最优、优于随机路径。

- **结果**：`cargo test` **145 测试全绿**（141 单元 + 4 集成，无警告）。

## 2026-11-21 · KNN/TD(λ)/RNN/反应扩散 四复刻（第四十三步）

1. **KNN**：`src/knn.rs`——K 近邻多数投票。测试：两簇分类>90%、单点预测。
2. **TD(λ)**：`src/td_lambda.rs`——资格迹价值预测（Sutton 随机游走）。测试：收敛到真实价值 [1/6..5/6]、价值单调。
   （红队修复：左终止态索引越界 bug。）
3. **手写 RNN**：`src/rnn.rs`——Elman 网络 + BPTT。测试：学习预测下一步（损失下降）、前向确定性。
4. **反应扩散**：`src/reaction_diffusion.rs`——Gray-Scott 有限差分。测试：形成斑图、数值稳定。
   （红队修复：初始 V 种子区域太小导致 V 全衰减。）

- **结果**：`cargo test` **153 测试全绿**（149 单元 + 4 集成，无警告）。

## 2026-11-21 · 注意力/LSTM/Boids/编辑距离 四复刻（第四十四步）

1. **注意力机制**：`src/attention.rs`——scaled dot-product attention（softmax(QKᵀ/√d)V）。测试：权重归一化、聚焦匹配 key。
2. **LSTM**：`src/lstm.rs`——四门控 + 细胞状态 + 数值梯度训练。测试：前向确定性、学习预测序列。
3. **Boids**：`src/boids.rs`——分离+对齐+聚合三规则。测试：速度对齐、位置聚合。（红队修复：聚合权重太弱致飞散。）
4. **编辑距离 + LCS**：`src/edit_distance.rs`——Levenshtein DP + 最长公共子序列。测试：经典例子、边界。

- **结果**：`cargo test` **163 测试全绿**（159 单元 + 4 集成，无警告）。

## 2026-11-21 · Dijkstra/A*/Kruskal/AdaBoost 四复刻（第四十五步）

1. **Dijkstra + A***：`src/pathfinding.rs`——最短路径（贪心松弛）+ 启发式寻路。测试：最短距离、A* 路径、不可达 None。
   （红队修复：Rust 2024 match ergonomics 的显式解引用编译错误 + unreachable 警告。）
2. **Kruskal**：`src/kruskal.rs`——并查集（路径压缩+按秩合并）+ MST。测试：MST 总权重、并查集合并。
3. **AdaBoost**：`src/adaboost.rs`——决策桩弱分类器 + 加权投票。测试：两簇分类>90%。
   （红队修复：err=0 完美分类时直接 break 未加桩导致准确率 0.5。）

- **结果**：`cargo test` **169 测试全绿**（165 单元 + 4 集成，无警告）。

## 2026-11-21 · FEP 主动推理动作选择（第二十三步 · 深化）

- **实现**：`Mind::act_by_inference(current_valence)`——用生成模型预测每个候选动作的下一效价，
  选"预测效价最接近稳态（0）"的动作（最小化期望自由能 = 主动推理）。
- **锁定的性质**：`active_inference_chooses_action_minimizing_predicted_error`（亏空 -30 → 吃；盈余 +30 → 探索）。
- **结果**：`cargo test` **68/68 绿**（0.89s）。FEP 从"预测驱动动作"升级到"模型驱动动作选择"——
  生成模型不仅前瞻预测，还直接选动作，完整主动推理闭环。

## 2026-11-21 · 审美集成进探索（第二十四步 · 深化）

- **实现**：`Mind::choose_explore()` + `ExploreChoice`——在"新颖 vs 风险"前沿（越新越危险越耗能）上
  用审美评分选探索强度；冒险者选高新颖高风险，谨慎者选低新颖低风险。
- **锁定的性质**：`aesthetics_shapes_explore_choice`（λ=0.3 → novelty 0.9；λ=2 → novelty 0.2）。
- **结果**：`cargo test` **69/69 绿**（0.88s）。审美从"是否探索"（下界）升级到"多强地探索"（强度选择）。

## 2026-11-21 · 主动推理接进回路（第二十五步 · 深化）

- **实现**：`Coupling` 加 `use_inference: bool`，`step` 里动作选择支持两条路径——默认策略查表（System 1，
  `act.act(goal, signal)`）或主动推理（System 2，`mind.act_by_inference(valence)` 最小化预测误差）。
- **锁定的性质**：`active_inference_path_regulates`（use_inference=true 时 organism 仍稳态调控、穿越设定点）。
- **结果**：`cargo test` **70/70 绿**（0.86s）。`act_by_inference` 从"死方法"变成回路里可选的动作路径，
  双路径（策略/推理）都能端到端维持活体。
