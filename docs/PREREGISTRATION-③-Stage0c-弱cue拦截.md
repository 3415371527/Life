# ③ Stage 0c 预注册：弱 cue 拦截（让「身体增量」可测；v1.0）

> 承接 Stage 0b v1.8 的 codex FAIL：20-tick cue-AR1 与 oracle 差 ≤0.021 < ε 地板 0.05，全网格「身体余量」不可测；把 cue-AR1 移出主判据会架空纲领 v4 §3.7/§4.1 的硬滤器。Stage 0c 不改世界/基板/能量/观测/控制器/统计，只改 **cue-only 主对照的记忆**：主 cue-AR1 变为**无记忆（1 tick）**，身体的时间积分（P 场）成为被测增量；20-tick cue-AR1 降为**强预测参照**（仅报告）。
> 这是控制设计的新预注册，不是调 Stage 0b 的失败网格。pilot 9–13 仅校准；train 601–612 / test 501–512。

## 0. 与 Stage 0b 的关系

- 世界（短命斑块 T=50/150/250、L=40、r=4、cue 窗 [T−20,T)、σ=3、组织输入=patch+cue、时序、边界、初值、§1.1 数值转换、RNG 流）**全部沿用 Stage 0b v1.6/v1.8 的冻结规格**。
- 观测 59 维、C2 597 符号/160B、线性 300 符号、进化 pop16/20/elite2/tournament3/3×300、train/test/exact sign-flip n=12、ε、B12/B1/B5/B4、反炼狱、代谢接地——全部沿用。
- **唯一改变：cue-only 主对照 = 无记忆 cue-AR1。**

## 1. cue-only 两个版本（钉死）

- **cue-AR1(memoryless，主对照)**：每 tick 取**当前 cue 样本** `q_t`（n_t=1，不平滑）；窗口内朝 q_t 走；窗口外保持最后一个 q_t 继续走到达（≤1 停）；从未见 cue→停；主导轴/平局/±32 同 Stage 0b §5。
- **cue-AR1(20-tick，强参照)**：Stage 0b 的 ÷n 20-tick 平均；**仅报告，不进 Step 1 max**。
- 理由：身体的可测增量是**时间积分/记忆**；若对照也做 20-tick 平滑，测到的只是「动力学变换 vs 相同平滑」，身体增量不可测。主对照必须是无记忆下界；强参照报告「身体是否超过一个同样会平滑的强 cue 跟随器」。

## 2. Step 1 主判据（cue-AR1 放回 max）

- **best-control = 七臂 max（train 选出）**：{cue-AR1(memoryless), 贪心, 无行动, 随机, 线性-无cue, 随机重连-无cue, 统计场-无cue, shuffle-无cue}（cue-ablated 定义同 Stage 0b v1.8：cue 观测 0 + 组织输入去 cue_field）。
- Step 1（C2/S2，test）：C2 > best-control + ε；ε=max(0.10×|best-control train 均值|,0.05)；exact sign-flip 2¹²，α=0.025。
- **C2 vs cue-AR1(20-tick)**：次要强参照，仅报告（不进门；若 C2≈20-tick cue，说明身体没有超过一个强平滑 cue 跟随器，但可能仍超过无记忆下界）。
- B12/B1/B5/B4 同 Stage 0b v1.8；C1 > best-control + ε 才 B5。

## 3. pilot 选点（新增第 7 条件）

- 世界/网格/c_maint/ep_seed/RNG 同 Stage 0b v1.6 §6；每点评估 random/noaction/oracle/greedy/cue-AR1(memoryless)/cue-AR1(20-tick)。
- **7 条件**（字典序第一）：
  1. 随机池化中位∈[125,175]；
  2. oracle 15/15=300；
  3. `gate(贪心,oracle,0.20,0.10)`；
  4. `gate(贪心,cue-AR1(memoryless),0.10,0.05)`（无记忆 cue 可学性）；
  5. `max(mean(贪心),mean(cue-AR1(memoryless)))>0`（预测参照 sanity）；
  6. `max(mean(贪心),mean(无行动),mean(随机))>0`（非预测对照 floor）；
  7. **`oracle − cue-AR1(memoryless) ≥ max(0.10×|cue-AR1(memoryless)|,0.05)`（身体余量可测门）**。
- 7 条件全灭⇒Stage 0c VOID（任务再重设计=新预注册；不调网格）。
- 正式门：`max(七臂 train) >0` 且 `oracle > max+ε`；失败按字典序下一个七条件点回退，全失败才作废。

## 4. 诚实先验

- 无记忆 cue-AR1 每 tick 追一个 σ=3 的噪声 q_t，会抖动/偏离盘；身体 P 场在 20-tick 窗口内积分 cue 场，可能显著更好——这正是被测增量。
- 若 C2 只追到 cue-AR1(20-tick) 水平而不超无记忆下界：B4（身体无增量）有效。
- 若第 7 条件全灭：Stage 0c VOID，任务需要更弱的 cue（只给一维/粗方向）或换任务；不调网格。

## 5. 待 codex 裁决

1. 把主 cue-AR1 改成无记忆、20-tick 降为强参照——是否真正让「身体增量」可测且不违反纲领 v4 的硬滤器（cue-AR1 在 Step1 max）？
2. 第 7 条件 oracle−cue ≥ ε 是否能保证身体余量可测？会不会与随机中位/oracle 全 300 再次空集？
3. 其他规格沿用 Stage 0b v1.6/v1.8，是否有未携带的 Stage 0b 修正？
4. 若 PASS，正式实现第一条做什么；若 FAIL，只列承重阻塞。
