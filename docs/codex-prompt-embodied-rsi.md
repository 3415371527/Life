你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

# 背景（已查证）

AYANE 是 mineflayer 机器人（`D:\game\game\Life\minecraft\bot\her.js`）+ Rust 脑（`src/`）。当前活体路径：

- `mind_server.rs`（TCP 127.0.0.1:17322）：每连接持 `Pipeline`（FEP soma/mind/alaya，`use_full_fep=true`），跑 `pipeline.step` → `fep_action`(Eat/Rest/Explore) 覆盖 goal；`SharedBrain.feed` 联想+巩固→alaya；`orient`(approach/avoid) 可覆盖成 flee。
- `minecraft_mind.rs`：`decide()` 算 valence/情绪 + goal（被 FEP 覆盖）；`utility_decide()` **写死效用表**选 11 动作。
- `evolve.rs`：`Genome{metabolism_decay, instinct_threshold, generative_order(1..8)}` + `generation_efficient` 代际选择，**独立模拟**；活体 genome 写死 `Genome::new(1.0,10.0)`，从不 mutate/reproduce。
- `rsi.rs`：已降格「提案+被裁决」，未接 MC。

**已诊断的核心缺口**：大脑输入只有 `{food,thirst,cold,threat,标量outcome}`，产出 3 粗目标 + 固定效用表选动作。每个动作的成功/失败/错误签名在 JS 里被丢弃（try/catch/console.log），从不回流进脑。所以脑学不到「我砍树失败因为没斧子」「放方块失败因为站目标格」——操作与脑之间是断的。

# 我的方案：具身自我改进回路（五层）

1. **L0 操作结果反馈通道**：`her.js` 每个动作返回结构化 `OperationResult{action,success,error(枚举错误码),cost,context}` 回传 mind_server（替代标量 outcome）。
2. **L1 操作自我模型**：新 `src/self_model.rs` 累计 `action→{n_attempts,n_success,error_histogram,avg_cost}`，派生 `deficiency=argmax(error_histogram)` 当成功率<θ；`alaya.self_list` 改读这里（「我 chop 30% 成功率、卡在 no_axe」）。
3. **L2 RSI 提案+工具获取**：`rsi.rs` 从 deficiency 触发提案 `{trigger:缺斧子, remedy:craft_stone_axe, expected:chop+70%}`；`verifier` 客观门执行后实测成功率是否真升；通过→固化 `tool_policy:deficiency→remedy`（可遗传）。
4. **L3 作用在脑的进化**：Genome 扩为 `{代谢,本能,order,联想学习率,巩固率,11动作效用权重,工具策略}`；活体 genome 在线 mutate+reproduce，fitness=真实MC{存活+任务+资源+工具获取}。**关键**：`generative_order` 的收益腿=「order 越高→对操作结果的预测模型越强→工具/运动规划越好」，当且仅当 L0 打通（脑有操作数据可建模）order 才有收益（现在 order 纯成本退化，因为没数据）。
5. **L4 运动原语优化**：place/hunt/pathfinder 执行参数化进 self_model，motor 改进须来自学到的参数不是改 JS。**L5 链接优化**：联想/巩固可塑性参数进 Genome，链接由操作结果熏习。

# 预注册杀线（客观数字门）

- K1：上线 30 分钟 self_model 累计≥2000 条操作结果、≥90% 带非空 success。
- K2：移除斧子后 self_list ≤60 tick 出「chop 缺斧子」（来自 error_histogram.no_axe 计数非硬编码），给回斧子后消失。
- K3：缺斧子→RSI 提案造斧子→verifier 通过→chop 成功率实测升≥+40% 且非硬编码。
- K4：G 代后真实 MC fitness 升，且消融对照证明升幅来自脑参数（记忆率/效用权重/工具策略）非仅代谢；脑参数遗传力≈0 判 FAIL。
- K5：一个 motor 缺陷经学习参数下降，修复非写死 JS。
- K6：连续代 fitness 上升速率/工具获取速率递增；3 代平台期判 FAIL 或降级线性。

# 请逐条裁决

1. L0→L1→L2 这条「操作结果→自我模型→RSI 提案补工具」回路，在 mineflayer+vanilla MC 上能不能**真闭合**？`error` 枚举错误码从 mineflayer 的异常里能不能可靠抽取（placeBlock/dig/pathfinder 的失败原因是否可观测）？
2. 「deficiency→remedy 工具策略可遗传」是不是把「学会用工具」偷换成「查表」？要真学，`tool_policy` 该怎么表达才不是硬编码（比如 proposal 从动作空间/合成表里**检索**而不是 if-else）？
3. `generative_order` 的收益腿「order 高→操作结果预测模型强」在**线性 MC 环境下**会不会还是学到 ≈0（跟现在 [[generative]] 注释一样）？如果会，认知进化就仍是空转——怎么给 order 一个**非退化**的收益信号？
4. 脑参数（学习率/效用权重/工具策略）在**单个体在线**（非种群、非模拟）下 mutate+reproduce，选择压够不够？还是要种群才有效？单个体怎么 reproduce 才有意义（不引入「复制粘贴」的假进化）？
5. K4 消融对照「只选代谢 vs 全脑」在单个体在线下**可不可行**（消融需要平行对照组，活体只有一个）？杀线本身是不是伪命题？
6. 这套设计整体能不能让「脑真学会用工具/知错/优化操作」落地，还是又变成「数据展示 + 写死逻辑」？如果整体 PASS，最薄的承重杀线是哪一条（K1~K6 里必须先过哪条，其余才有意义）？

VERDICT=PASS/FAIL
