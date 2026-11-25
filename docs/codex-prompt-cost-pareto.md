你是对抗评审（第二路）。不放水。逐条结论，末行 VERDICT=PASS/FAIL。

背景：上一轮你 PASS 了「实测成本 → 帕累托 fitness → 选择压缩」主线，但留了三条非致命瑕疵：
① `predict_cost_ops=3×order` 是「单位成本模型」（真实 predict 多一次除法 ≈3k+1）；
② 用的是标量 fitness（存活下限 + 成本最小化），不是真帕累托支配；
③ cost-OFF 断言 `≥ o0-1` 偏松。

本轮做了两处升级，请终审是否到位、有没有新坑。

升级一：真实操作计数（替代 3×order 模型）
- `GenerativeModel::predict_counted(v, effect) -> (f64, u64)`：从实际循环逐条计数 ops（order=1 → 3 ops；order=k → 3+1+3(k−1)=3k+1），`predict()` 委托给它。
- `Mind` 加 `ops: Cell<u64>`，`counted_predict` 累加真实 ops（含 `learn` 内部那次 predict 也手动计）；`total_ops()` 返回总真实操作数。
- `fitness_efficient` 改用 `c.mind.total_ops()`（真实累加），不再用 `predict_calls × 3×order`。

升级二：真帕累托前沿（替代标量 fitness）
- `pareto_dominates(a, b)`：存活≥ 且 成本≤ 且至少一维严格。
- `pareto_ranks(fitness)`：NSGA-II 非支配排序，返回每个候选的 rank（0=非支配前沿）。
- cost-ON 测试改用 `pareto_ranks` 选择：前沿优先（rank 升序），同前沿内成本升序。

连带修复：
- `mutate` 的 order 基因变异从 i32 `gen_range(0..=2)` 改回 f64 `gen_range(-delta..=delta)` 再映射 -1/0/+1（保持与其它基因 RNG 消耗一致，不扰动固定种子的 poet 测试）。
- cost-OFF / cost-ON 初始改为均匀 [1,8]（起点即反射边界的平稳分布）；cost-OFF 断言从 `≥ o0-1` 改为 `≥ 3`（理由：纯存活下 order 因遗传漂移+反射边界向均匀[1,8]中性漂移，中位~4.5，但不塌到 cost-ON 的 1）。

当前：全仓 180 通过 0 失败（含 8 条 cost_mainline：1 ignored bench），墙钟 bench r=0.9957≥0.9。

逐条裁决（PASS/FAIL + 承重杀线）：
1. `predict_counted` 的真实计数（3k+1）是否已名实相符？还有没有「单位成本模型」的残留？
2. `pareto_ranks`（NSGA-II 非支配排序）是否正确？`pareto_dominates` 的支配定义（存活≥成本≤且至少一维严格）对两维（存活最大化、成本最小化）是否正确？
3. cost-ON 用帕累托前沿选择后，存活平坦时是否正确地退化成「选最便宜」？会不会引入新的退化或假阳性？
4. cost-OFF 断言 `≥ 3` 是不是「改门槛放水」？纯存活下 5→3 的中性漂移是真实遗传漂移还是隐藏的向下偏置？怎么才算测干净？
5. `mutate` 的 f64 映射 -1/0/+1（thirds）是否真的无偏（等概率）？还是引入了新的边界/半格偏置？

末行 VERDICT=PASS/FAIL。
