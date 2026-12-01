# ③ Stage 0d 预注册：部分 cue 拦截（x-only cue；身体补 y；v1.1）

> v1.0 被 codex FAIL 的三条承重：(a) pilot 条件 4（x-only cue vs 贪心）与条件 6 联合后大概率空集；(b) 组织 cue 场被静默改成 true-p_k-centered（第二改动），违反「唯一改动」；(c) PASS 方向无**身体消融臂**——C2 可用 cue_x+贪心过门槛而不碰身体 y，归因不成立。v1.1 修：**控制器 cue = q_t.x（同一 q_t 的 x 分量，不引入新 RNG/不改组织场）**；**Step1 max 加 body-cue-ablated C2 臂**（同架构、组织输入只 patch、cue_x 保留）；**删除条件 4**，pilot 用 6 条件（1/2/3/5/6/7）；9 臂计数钉死。

## 0. 与 Stage 0b 的关系

- 世界（短命斑块 T=50/150/250、L=40、r=4、cue 窗 [T−20,T)、σ_cue_field=3、组织输入=patch+cue_field、时序、边界、初值、§1.1 数值转换、RNG 流）**全部沿用 Stage 0b v1.6/v1.8**。
- 观测、C2/线性、进化、train/test、exact sign-flip n=12、ε、B12/B1/B5/B4、反炼狱、代谢接地**沿用**，仅观测维度因 cue 从 2 维变 1 维而变（见 §2）。
- **唯一改动：控制器 cue 通道 = q_t.x（1 维）；y 不给。组织 cue 场仍同 0b（centered at q_t，σ=3），身体可通过 P 场补 y；不引入新 RNG。**

## 1. 世界/cue/身体

- 斑块表、cue 窗、cue 场（组织输入）同 Stage 0b：**cue 场 centered at q_t（每 tick 噪声中心，σ=3）**，不是 true p_k。
- **控制器 cue 观测（1 维）**：`cue_x = q_t.x`（窗口内每 tick；窗口外=0）；**不提供 y**；**不引入新 RNG**（q_t 的 2D 噪声流同 0b；y 分量只进组织场）。
- 组织（身体）输入：`patch_field + cue_field(2D)`；P1/P2 场编码完整 2D cue（可推 y）。
- forager/观测 59→**58 维**：全局粗 P1/P2 32 + 局部 3×3×2 18 + E 1 + alive 1 + 上一动作 5 + **cue_x 1**。
- 竞争/能量/时序/边界/初值同 Stage 0b。

## 2. 控制器/基因组（58 维）

- C2：58→8 tanh，8→8 递归，8→5；权重 58·8+8·8+8·5=464+64+40=568；偏置 21；共 **589 符号**=1178 bit=147.25B；容器 **160B**。
- 线性：58→5 权重 290+偏置 5=**295 符号**=590 bit=73.75B；同 160B 容器；同 init/突变/调度。
- 2-bit 码/突变/进化超参同 Stage 0b。

## 3. 对照（真 20-tick cue-AR1 放回 Step1 max）

- **cue-AR1（x-only，20-tick ÷n）**：只对 cue_x 做 20-tick 平均 → x̂；朝 (x̂, 当前 y) 走（主导轴/平局/±32 同 Stage 0b）；窗口外继续走到 x̂；≤1 停。**这是 Step1 max 的一员（真 AR1，不是 memoryless）**。
- **贪心/无行动/随机**：同 Stage 0b；贪心只追当前活跃斑块（不用 cue）。
- **cue-ablated 非预测版**：cue_x=0 + 组织输入去 cue_field（只 patch_field）；用于贪心/无行动/随机/线性/随机重连/统计场/shuffle。
- **oracle**：活跃→当前中心；cue 窗→真实 p_k（x,y 都知道）；否则停。
- **body-cue-ablated C2（身体消融臂）**：同 C2 架构/同进化预算/同 cue_x，但**组织输入只 patch_field（无 cue_field）**，观测 P 来自该无 cue 身体；用于判定 C2 的 PASS 是否来自身体补 y。
- Step1 max = {cue-AR1(x-only,20-tick), 贪心, 无行动, 随机, **body-cue-ablated C2**, 线性-无cue, 随机重连-无cue, 统计场-无cue, shuffle-无cue}（9 臂；**基数钉死为 9**）。C2 必须 > 该 max + ε；**身体归因 = C2 vs body-cue-ablated C2**（前者多 cue_field，后者只 patch）。

## 4. pilot 7 条件（字典序第一）

- pilot 9–13 ×3=15；ep_seed=s*100+ep；RNG 同 Stage 0b；每点评估 random/noaction/oracle/greedy/cue-AR1(x-only,20-tick)。
- 条件（**v1.1 删除原条件 4「gate(贪心,cue x-only)」**——x-only cue 捕获≈14% oracle，与条件 6 联合大概率空集；cue-AR1 x-only 仍在 Step1 max/正式门里承重）：
  1. 随机池化中位∈[125,175]；
  2. oracle 15/15=300；
  3. `gate(贪心,oracle,0.20,0.10)`；
  4. `max(mean(贪心),mean(cue-AR1(x-only)))>0`；
  5. `max(mean(贪心),mean(无行动),mean(随机))>0`；
  6. **`oracle − cue-AR1(x-only) ≥ max(0.10×|cue-AR1(x-only)|,0.05)`**（身体余量可测门）。
- 6 条件全灭⇒Stage 0d VOID（任务再重设计=新预注册；不调网格）。pilot 仍评估 x-only cue-AR1（条件 4/6 需要）。
- 正式门：`max(9 臂 train)>0` 且 `oracle > max+ε`；失败按字典序下一个**六条件**点回退，全失败才作废。

## 5. 为什么这次身体增量可测

- cue-AR1 只知道 x；它把 y 留在原地，只有斑块 y 恰好接近时才捕获。身体 P 场编码完整 2D cue，C2 可补 y——**结构性的身体增量**。
- **身体归因 = C2 vs body-cue-ablated C2**：同架构/同 cue_x/同进化预算，前者组织输入含 cue_field（可补 y），后者只 patch（无 y）。C2 必须在 Step1 max（含 body-ablated C2）上赢 +ε；若 C2 只赢 x-only cue-AR1/贪心而不赢 body-ablated C2，则 PASS 不归因于身体补 y（最多归因于 cue_x+泛化）。
- oracle 知道 x,y；oracle−cue 差距来自 y 的缺失，远大于 Stage 0b 的 0.02；第 6 条件可达。
- 若 C2 不超 body-ablated C2：B4（身体无法补 y）是有效负结果，不再是被 cue 平滑副本架空。

## 6. 诚实先验

- x-only cue-AR1 的捕获约为 full-cue 的 y 命中率；oracle−cue 会大；但 cue-AR1 仍可能通过随机 y 命中获得一些捕获；第 6 条件大概率可达。
- 身体 P 场是否真的编码 y：组织输入是 2D cue 场；P1/P2 的 16×16 空间场应保留 y 信息；全局粗 P 观测应可读出。若 C2 学不到，B4。
- 若第 6 条件全灭：Stage 0d VOID，任务需要更强的身体通道（如局部 cue 场观测）或换任务；不调网格。

## 7. 待 codex 裁决

1. 控制器 cue=q_t.x + 0b 的 q_t-centered 2D 组织 cue 场（唯一改动、无新 RNG），是否真正让身体补 y 结构性可测、同时真 20-tick AR1 在 Step1 max（不架空硬滤器）？
2. **body-cue-ablated C2**（同架构/同 cue_x/组织只 patch）是否足以把 PASS 归因到身体补 y？C2 赢 x-only/贪心但不赢 body-ablated 时，预注册是否已判「不归因」？
3. 58/589/160B/295 算术；cue_x 1 维 vs 2D 组织场无泄漏？
4. 6 条件（第 6 条 oracle−cue≥ε）是否与随机中位/oracle 全 300 空集？需要先 dry-run x-only 臂（9–13 全点）再冻结吗？
5. 9 臂基数/回退/文本一致？若 PASS，正式实现第一条做什么；若 FAIL，只列承重阻塞。
