你是对抗评审（第二路）。不放水。逐条结论，末行 VERDICT=PASS/FAIL。

背景：你上一轮复审给了 VERDICT=FAIL，四条承重杀线。现四条已全部修掉，请终审。

上一轮的四条 + 本轮的修法：

1. 「E 的对照不充分（随机亲代是中性突变检验，非选择对照）」→ 已改：`pure_survival_selection_does_not_compress_order` 现在用**与 cost-ON 同一套选择循环**（评分→排序→取 top32→变异），但 fitness=纯存活（cost 系数=0），并加随机 tie-break（`gen_range(0..1e6)`）避免「取前 32」人为偏置。从 order≈6 起跑 40 代，断言中位 order 不塌到 1（≥ o0-1）。

2. 「边界仍是有效吸收（raw 只在 develop clamp，可走到负值）」→ 已改：`generative_order_raw` 改 **u8 整数**，`mutate` 内做 -1/0/+1 后**立即 clamp [1,8]**（反射边界），`develop` 直接透传（删 round，无半格偏置）。新增 `boundary_is_reflecting_uniform_stationary`：从 order=1 出发 10 万次变异，每阶占用 ≈1/8（±0.02）。

3. 「成本口径名实不符（ticks×predict_cost_ops 是静态建模，且 6→1 与 2400→600 自相矛盾）」→ 已改：`Mind` 加 `predict_calls: Cell<u64>` 计量打点，在 predict 调用点真实计数；`fitness_efficient` 用 `predict_calls × predict_cost_ops`。数字已自洽：order 6→1，实测成本 7182→1197，降 83.3%（= 18→3，不再是矛盾的 75%）。

4. 「收尾未做（DECISIONS 不变量、墙钟 bench）」→ 已做：DECISIONS.md 追加条目（3 基因不变量、fitness 双路径、order 的默认/发育/突变口径）；墙钟相关性 bench `wall_clock_correlates_with_ops`（#[ignore] 手动跑）实测 **r=0.9911 ≥ 0.9**。

当前测试状态（tests/cost_mainline.rs 6 条全绿 + tests/cost_kill_line.rs 1 条）：
- predict_cost_ops 单调（3×order）
- survival_flat_across_order_no_nan（存活平坦 <10%）
- pure_survival_selection_does_not_compress_order（cost-OFF 选择对照）
- cost_term_compresses_order_at_matched_survival（cost-ON：order 6→1，成本 7182→1197，降 83.3%，存活 200→200）
- mutation_is_symmetric_no_downward_bias（单步均值无偏）
- boundary_is_reflecting_uniform_stationary（每阶占用 ≈1/8）
全仓：166 通过 + 2 个改动前就存在的失败（learned_agent WIP，只依赖 soma，与本任务无关）。

逐条裁决（PASS/FAIL）：
1. cost-OFF 选择对照是否已真正等同 cost-ON 的选择循环（唯一差是 cost=0）？随机 tie-break 是否够诚实？
2. 反射边界（整数 + mutate 内 clamp）是否真正消除了吸收边界？平稳分布检验（≈1/8）是否足够？
3. 成本口径（真实 predict_calls 计数 × 3×order）是否已名实相符？还有没有「静态建模」的残留？
4. 是否还有任何承重杀线未补？还是可以翻 PASS？

末行 VERDICT=PASS/FAIL。
