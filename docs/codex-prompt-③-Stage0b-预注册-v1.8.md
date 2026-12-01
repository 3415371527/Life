你是对抗评审（第二路）。只审 Stage 0b v1.8 是否修掉你 v1.7 FAIL 的三条承重（非预测集保 cue 自毁；Step1 ε 锚含 cue 不可达；文本不一致）。不放水。末行 `VERDICT=PASS/FAIL`。

v1.8 已改 `docs/PREREGISTRATION-③-Stage0b-短命斑块拦截.md`：

## 1. 非预测集 = cue-ablated
- 定义 cue-ablated 版本：**cue 观测置 0 + 组织输入去掉 cue_field（只 patch_field）**；用于贪心/无行动/随机/同维线性/随机重连/统计场/shuffle 的非预测版本。
- cue-present 版本（cue-AR1、线性+cue、C2+cue）是**预测参照**，不进 Step1 的 max。
- 正式可行性门：`max(cue-ablated 非预测) > 0` 且 `oracle > max(cue-ablated 非预测)+ε`。

## 2. Step1 主判据 = vs 非预测 max
- 主问题改为 C2 > **非预测（cue-ablated）对照 max** + ε；ε=max(0.10×|best-control train 均值|,0.05) 锚在非预测 max。
- **C2 vs cue-AR1 降为次要预测参照，仅报告、无门**：本任务 oracle−cue 余量 ≤0.021 < ε 地板 0.05，身体增量在此 ε 下不可测；报告差值与 CI，不写结论。
- C1 > 非预测 max + ε 才触发 B5。

## 3. 文本一致
- §0 主问题/Step1 均写「非预测（cue-ablated）对照 max」；§5 无行动/随机属于非预测集（删 sanity 句）；§6 回退/作废计数改「六条件」；§6 第 5 条件降为「pilot 预测参照 sanity」，第 6 条件代理非预测 max。
- pilot 1.6 实测仍：(0.007,0.040) 六条件全过（random 159、oracle 2.72、greedy 0.678、cue 2.705）；正式门 oracle 2.72 > 0.678+0.0678 可过；cue-ablated 统计场/shuffle 预计 ≤greedy（无 cue），不再自毁。

请只审：
1. cue-ablated 定义是否真正切断 cue（观测置 0 + 组织输入去 cue_field）？统计场/shuffle/随机重连的 cue-ablated 版本是否不再能学到 cue≈oracle？
2. 主判据 vs 非预测 max、次要 C2 vs cue-AR1 仅报告——这个拆分是否与「③ 信息处理 = 身体+cue 是否有用」一致？会不会把「身体只是 cue 延迟副本」这一关键负结果藏掉（现在只在次要报告里）？
3. 文本一致性/回退/计数是否已钉？
4. 若 PASS，正式实现第一条做什么；若 FAIL，只列承重阻塞。

逐条结论 + 承重杀线，末行 VERDICT。
