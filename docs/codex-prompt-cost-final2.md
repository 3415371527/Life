你是对抗评审（第二路）。不放水。逐条结论，末行 VERDICT=PASS/FAIL。

背景：上一轮你审「帕累托 + 真实计数」给了 VERDICT=FAIL，两条承重：
① 真实计数没落地——`predict_cost_ops=3×order` 旧模型还在、测试锁的仍是旧模型、learn 内部 predict 少记一次；
② cost-OFF 断言 `≥3` 放水。

本轮修法（逐条对账）：

① 真实计数彻底落地：
- 删掉 `GenerativeModel::predict_cost_ops()`（3×order 旧模型）与 `Mind::cost_ops()`。
- 新增 `GenerativeModel::learn_with_prediction(..., prediction)`：`learn()` 内部先 `predict` 再委托给它；`Mind::perceive` 里改为「先 `counted_predict` 一次得到 learn 的预测，再喂给 `learn_with_prediction`」——不再重复 predict，也不再用一次多余的手工 `predict_counted` 去「补」。现在每个学习 tick 执行 2 次 predict、计 2 次（账实一致）。
- 测试 `predict_ops_strictly_increases_with_order` 改用 `predict_counted()`，断言 order=1→3、order=k→3k+1。
- bench 的 x 轴改用 `predict_counted(0,0).1`（真实 ops），不再是 3×order。

② cost-OFF 测干净：
- 多种子（4 个 seed）跑 cost-OFF 选择循环，断言「平均中位 ≥ 4」（反射边界平稳分布均匀[1,8] 中位≈4.5），并显式与 cost-ON 拉开差距：cost-ON 加断言 `o1 ≤ 2`（塌到最小值）。
- 实测：cost-ON order 5→1（成本 6384→1197，降 81.2%）；cost-OFF 4 种子中位 [3,6,3,5] 均值 4.2。

当前全仓 180 通过 0 失败（cost_mainline 7 条 + 1 ignored bench），墙钟 bench r=0.9959≥0.9。

逐条裁决（PASS/FAIL）：
1. 真实计数是否已「名实相符」且无残留旧模型/死代码？learn 的 predict 是否已精确计到？
2. cost-OFF 多种子断言（均值 ≥4 + cost-ON ≤2）是否已测干净，不再放水？
3. 是否还有任何承重杀线未补，还是可以翻 PASS？

末行 VERDICT=PASS/FAIL。
