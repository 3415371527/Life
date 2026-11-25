逐条裁决（源码 + 实跑对账）：

1. 存活下限：PASS。`s` 的定义域就是 `[0, max_ticks]`（循环最多跑 `max_ticks` 次），所以 `s < max_ticks` 等价于 `s != max_ticks`，把 `(1,~0)` 到 `(max_ticks-1,~0)` 全部覆盖，不再只挡 `s==0`。映射后非 viable = `(0, u64::MAX)`，任何 viable `(max_ticks, c)` 在 `pareto_dominates`（`a.0>=b.0 && a.1<=b.1 && 至少一维严格`）下都严格支配它，泄漏被封死。唯一边角是 `max_ticks==0` 时 `s<0` 恒假，但此时 `fitness[order[0]].0==0` 仍会返回 `None`，不会误判为存活，不是真泄漏。

2. 置换对照：PASS（但留有余量，两处必须修）。实跑 `cargo test --test cost_mainline` 确认 `perm_order=5`（cost-ON=1，cost-OFF=7），即反序后不再塌到 1，对照确实拆掉了「cost∝order」的同义反复。但两点：
   - 代码注释写「最低 cost 标签给最高 order 的候选（负相关）」是错的。实际是 `fit[i].1 = orig[n-1-i]` 按**下标**镜像，不是按 order 排序；它产生的是近零相关（靠变异 order 的 i.i.d. 才实现解耦），不是负相关。
   - `assert!(perm_order >= 3)` 是单种子、单边、阈值低于中性均值 4.5 的弱断言：它只能排除「塌到 1/2」，检不出「轻微下偏到 3」。纯存活对照实测中位 `[3.0, 6.0, 3.0, 5.0]`，说明中性漂移本来就常落在 3，`>=3` 的余量很薄。建议改多种子 + `>=4` 或与 cost-OFF 基线对拍，否则有挑种子的嫌疑。

3. `Option<Genome>` 灭绝返回：PASS。viable 恒支配非 viable，故只要存在 viable，rank-0 前沿必含 viable；`fitness[order[0]].0 == 0` 精确等价于「无任何 viable」，返回 `None` 不掩盖真实死亡。亲代作为候选之一被保留不是「回退掩盖」——亲代真活着就是没有灭绝。`rg` 全仓只发现一处调用（测试里 `.expect("不应灭绝")`），无未处理 `None` 的悬空调用点。

4. 剩余承重杀线：无新增杀线未补，可翻 PASS。但留两条非承重的测试质量债：其一，`generation_efficient_compresses_order_vs_survival_only` 用旧 `generation`（共享食物池 + 比例选择）当 cost-OFF 基线，与 `generation_efficient`（独立账本 + 帕累托）不是同一选择回路，`on_order < off_order` 的对比是混淆变量（真正的同回路 cost-OFF 对照在 `pure_survival_selection_does_not_compress_order` 里，但两条命名的不是它）；其二，`survival_flat_across_order_no_nan` 在 food=10000 下所有 order 都活满 200，命题B 的「存活平坦」只被弱刺激。

全仓实跑：`168 + 1 + 9 + 4 = 182` passed，`0` failed，`1` ignored，与声明一致。

VERDICT=PASS