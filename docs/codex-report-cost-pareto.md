逐条终审（基于 `D:\game\game\Life` 实代码，非仅凭描述）。

1. **FAIL（承重）**。`predict_counted` 本体正确：order=1→3，order=k≥2→3+1+3(k−1)=3k+1，`predict()` 也委托给它（[generative.rs](D:/game/game/Life/src/generative.rs:45)）。但「替代 3×order」未落地：`predict_cost_ops()` 仍返回 `3*order`（[generative.rs](D:/game/game/Life/src/generative.rs:91)），并被 `Mind::cost_ops()` 继续暴露（[mind.rs](D:/game/game/Life/src/mind.rs:115)）；最致命的是 [cost_mainline.rs](D:/game/game/Life/tests/cost_mainline.rs:31) 的 `predict_cost_ops_strictly_increases_with_order` 仍调用 `predict_cost_ops()` 且断言 `ops == 3*order`——即真实计数 3k+1 没有任何测试锁住，命题D验的仍是旧单位模型。另有两处残留/账实不一：bench 仍以 `3.0*order` 为 x 轴且注释明写「3×order」；`perceive` 里 learn 内部那次 predict（经 `prediction_error→predict`）并未计入 ops，代码用一次多余的手工 `predict_counted` 去「补」（[mind.rs](D:/game/game/Life/src/mind.rs:200)），净效果是每个学习 tick 少记一次 predict（实际执行 3 次、只计 2 次）。`predict_calls` 字段与 getter 已成为旧模型死代码。

2. **PASS**。`pareto_dominates`（存活≥、成本≤、至少一维严格）对「存活最大化 + 成本最小化」两维正确；`pareto_ranks` 是标准 NSGA-II 非支配排序（dominated_by 计数 + 支配链，rank 0=前沿），`pareto_front_is_correct` 三个用例全对。

3. **PASS**。存活全平（=FLOOR）时非支配前沿即最低成本个体，同 rank 内成本升序，正确退化为「选最便宜」。不引入假阳性：`s1>=FLOOR` 兜底末代存活，且「存活对 order 平坦」由 `survival_flat_across_order_no_nan` 单测保证。小注：低存活低成本与高存活高成本会共享 rank 0，但成本升序 tie-break 仍偏向便宜个体，方向正确。

4. **FAIL（未测干净）**。`>=3` 是放水：初始均匀 [1,8] 的中位实为 5（注释写 [4,8]/中位6 已陈旧），纯漂移平稳中位≈4.5；`>=3` 只能抓「塌到 ≤2」，既不能证明「中性漂移到均匀 [1,8]」，也区分不了「漂移到 4.5」与「隐藏向下偏置到 3.0」。漂移本身确实是中性漂移（thirds 无偏 + clamp 反射，由第 5 条两条单测兜底），但这条 cost-OFF 断言本身没证明这一点。测干净做法：多种子断言 cost-OFF 中位落在 ~4.5 附近（或对整段分布做均匀性检验），并显式与 cost-ON（≈1）拉开差距（如 cost-ON≤2 且 cost-OFF≥4）。

5. **PASS**。`gen_range(-delta..=delta)` 三等分映射 -1/0/+1，每段测度各 1/3，无偏；`clamp(1,8)` 是反射边界（非吸收），平稳分布均匀。`mutation_is_symmetric_no_downward_bias`（order=4 均值保持 4.0）与 `boundary_is_reflecting_uniform_stationary`（10 万步各阶≈1/8）两条已锁死，无新边界/半格偏置。

VERDICT=FAIL