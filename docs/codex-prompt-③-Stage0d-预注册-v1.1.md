你是对抗评审（第二路）。只审 Stage 0d v1.1 是否修掉你 v1.0 FAIL 的三条承重（条件 4 空集；组织场 true-p_k 第二改动；无身体消融臂）。不放水。末行 `VERDICT=PASS/FAIL`。

v1.1 已改 `docs/PREREGISTRATION-③-Stage0d-部分cue拦截.md`，并跑了 x-only pilot（日志 `eval/nl-results/stage0d-pilot.log`）：

1. **组织场恢复 0b 原样**：cue 场 centered at q_t（每 tick 噪声中心，σ=3），不是 true p_k；**控制器 cue = q_t.x**（1 维），不引入新 RNG；唯一改动=控制器 cue 从 q_t 的 2D 降为 x 分量。
2. **body-cue-ablated C2 臂**：同 C2 架构/同进化预算/同 cue_x，但组织输入只 patch_field（无 cue_field）；Step1 max = 9 臂（含它）；**身体归因 = C2 vs body-ablated C2**；C2 赢 x-only/贪心但不赢 body-ablated ⇒ 预注册判「不归因身体补 y」。
3. **删除 pilot 原条件 4**（gate(贪心,cue x-only)）；pilot 6 条件 = 随机中位/oracle 全300/gate(贪心,oracle)/max(贪心,cue)>0/max(贪心,无行动,随机)>0/oracle−cue≥max(0.10|cue|,0.05)。x-only pilot 实测：(0.007,0.040) 六条件全过，cue=0.158、greedy=0.678、oracle=2.72；首过点 (0.007,0.040)。
4. 9 臂基数/回退/文本一致：正式门 max(9 臂 train)>0 且 oracle>max+ε；回退下一个六条件点。

请只审：
1. 控制器 cue=q_t.x + 0b 的 q_t-centered 组织场，是否真的是「唯一改动」、无第二改动、无新 RNG？58/589/160B/295 算术与无泄漏是否成立？
2. body-cue-ablated C2 是否足以把 PASS 归因到身体补 y？C2 赢 x-only/贪心但不赢 body-ablated 时「不归因」是否已钉死？
3. pilot 六条件（x-only 实测）是否不再空集？(0.007,0.040) 的 cue=0.158/greedy=0.678/oracle=2.72 是否自洽？9 臂正式门 oracle 2.72 > max(9 臂)+ε 是否可达（body-ablated/贪心约 0.68）？
4. 还有承重阻塞吗？若 PASS，正式实现第一条做什么；若 FAIL，只列承重阻塞。

逐条结论 + 承重杀线，末行 VERDICT。
