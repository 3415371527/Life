你是对抗评审（第二路）。只审 Stage 0b v1.7 的**门修正**是否成立；v1.6 已 PASS，其余内容不重开。不放水。末行 `VERDICT=PASS/FAIL`。

## 事实（pilot 已跑，日志 eval/nl-results/stage0b-pilot.log）
- v1.6 预注册的 5 条件在 (0.007,0.010) 首过：random 中位 159、oracle 15/15=300、gate_win、gate_learn、max(greedy,cue)>0。
- 但 **cue-AR1=0.0391 ≈ oracle=0.0325**（greedy=−0.4502）。继承的正式可行性门「oracle > best-control + ε（best-control 含 cue-AR1）」在 (0.007,0.010) 必败（oracle < cue+0.05），且所有 cue≈oracle 的点都必败——任务本身可学，但门会自毁。
- 这不是结果调参：是「oracle 门」与「C2 主判据」混用了同一个 best-control 集合。

## v1.7 修
1. **oracle 可行性门只对非预测对照**：非预测集 = {贪心, 随机重连, 统计场, shuffle, 无行动, 随机}（**不含 cue-AR1**）。门 = max(非预测) 净能量均值>0 且 oracle > max(非预测)+ε。
2. **C2 的 Step 1 best-control 仍是六臂（含 cue-AR1）** train 选出、test 比——C2 必须赢可学 cue 才算身体增量；赢不了 = B4（身体只是 cue 延迟副本）。
3. pilot 加**第 6 条件**：`max(mean(贪心), mean(无行动), mean(随机)) > 0`（非预测对照 max>0 的 pilot 代理；不含 cue）。
4. 重跑 pilot：首过点从 (0.007,0.010) 变为 **(0.007,0.040)**（greedy=+0.678、oracle=2.72、cue=2.705），六条件全过；正式门在 train 的非预测 max 预计=greedy 0.678、oracle 2.72>0.746，可过。

## 请只审
1. oracle 门排除 cue-AR1、C2 Step1 仍含 cue-AR1——这个拆分是否逻辑正确、是否与「C2 必须赢可学预测器」的主判据一致？会不会放过一个其实不可判别的任务（非预测 max>0 但 oracle 只略高）？
2. 第 6 条件 max(greedy,noaction,random)>0 作为非预测 max 的 pilot 代理是否够？统计场/shuffle/随机重连不在 pilot，正式门可能更高——回退规则（按字典序下一点）是否覆盖？
3. (0.007,0.040) 的六条件/正式门数值是否自洽？有没有新的自毁路径？
4. 若 PASS，正式实现第一条做什么；若 FAIL，只列承重阻塞。

逐条结论 + 承重杀线，末行 VERDICT。
