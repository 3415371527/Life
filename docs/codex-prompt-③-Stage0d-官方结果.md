你是对抗评审（第二路）。只审 Stage 0d 正式 12-seed 结果的解释是否诚实、B4 是否成立、下一步是否越线。不放水。末行 `VERDICT=PASS/FAIL`。

## 事实（冻结预注册 v1.1，未调任务/网格）
- harness `src/bin/metabolic_info_stage0d.rs`；日志 `eval/nl-results/stage0d-official.log`；冻结点 (0.007,0.040)。
- 可行性门（train 601–612, S2）：PASS。best_arm=Greedy；max_train=0.8472；oracle_train=2.8026；ε=0.0847。
- 9 臂 train 均值：CueAR1 0.0261；Greedy 0.8472；NoAction −0.1500；Random −1.0040；C2Ablated −0.2354；LinearAblated −0.1500；Rewired −0.8715；StatField −0.1500；Shuffle −0.1500。
- test 501–512：C2_S2 约 −0.35~−0.63；Greedy −0.04~2.55；C2_S1 约 −0.35~1.23（seed507 +1.226）；ablated C2 约 −0.21~−0.56；oracle 1.14~4.23；x-only cue −0.75~1.28。
- Step1 C2_S2 vs best(Greedy)：mean=−1.6081，sign-flip p=1.0000 ⇒ FAIL。
- Step2 C2_S2 vs C2_S1：mean=−0.3486，p=1.0000 ⇒ FAIL。
- ATTR C2_S2 vs body-ablated：mean=−0.0910，p=0.9492（身体消融无正增量）。
- 按预注册 Step1/Step2 false ⇒ **B4**；未跑回退点（首点 gate 已过）；未调任务。

## 关键疑问
C2 的绝对值**低于 no-action（−0.15）**：C2_S2≈−0.5、C2Ablated train −0.235，都低于恒定不动。这意味着控制器/进化本身连「基本追踪」都没学到，而不只是「身体没用」。预注册没有 C2 的**正对照**（如监督式 cue-following warm-up）。因此现在把失败归因于「身体 P 场没有 y 信息」是不干净的；更可能是 58→8 RNN + pop16/20 代 + 3×300 的预算/架构不足，或 harness 实现问题。

## 我的诚实口径
「本冻结配置下 C2 未超过 9 臂 max；身体消融无正增量。」不写「身体不能补 y」「身体无用」「组织无信息」。

## 请审
1. B4 是否成立？C2 低于 no-action 时，B4 的「无信息处理超出对照」是否是有效结论，还是只能说「控制器/预算不足，实验对 ③ 无信息」？
2. 是否**必须**补仪器级正对照（监督 cue-following warm-up / 直接给 greedy 动作的监督目标）才能解释？补正对照是否算「调任务」（我认为是仪器校验，不是改 cue/网格/冻结规则）？
3. harness 有没有明显实现 bug 会让 C2 学不到（例如 58 维观测顺序、P 场时序、C2 递推/突变、动作映射、身体消融）？还是 8.4s 的全跑说明只是预算小、正常失败？
4. 下一步的正确动作：新预注册提高控制器/预算/换架构（不是回头调 Stage 0d），还是先做正对照？请给优先级。
5. 若补正对照仍失败：结论怎么写？若正对照通过而 C2 仍不超 max：B4 归因是否干净？
6. 有没有过度声称/漏掉的对照（S2/S1、9 臂、body ablation、threshold-off）？

逐条结论 + 承重杀线，末行 VERDICT。
