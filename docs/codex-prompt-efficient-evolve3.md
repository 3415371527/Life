你是对抗评审（第二路）。不放水。逐条结论，末行 VERDICT=PASS/FAIL。

背景：上一轮你审「generation_efficient 接进真实循环」给了 FAIL，三条承重：
① 存活下限只挡 `s==0`，濒死未死的 (1,~0) 会因成本 tie-break 霸前沿；
② 置换对照必须补（cost∝order 同义反复）；
③ 亲代回退掩盖灭绝。

本轮修法（贴源码对账）：

① 存活下限：
```rust
let (s, c) = fitness_efficient_genome(g, food_supply, max_ticks);
if s < max_ticks { (0, u64::MAX) } else { (s, c) }   // 未活满即非 viable，被 viable 者支配
```
现在不只挡 s==0，也挡 s∈(0, max_ticks)。viable = 活满 max_ticks。

② 置换对照（tests/cost_mainline.rs `permuted_cost_does_not_compress_order`）：
- 每代对 fit 的 cost 标签做反序置换（cost 与 order 解耦），再帕累托选择。
- 实测：置换后 order 中性漂移到 5（不塌到 1）；断言 `perm_order >= 3`。
- 对比：cost-ON（generation_efficient）order 8→1；cost-OFF（旧 generation）order 8→7；置换 order 8→5。

③ 灭绝返回 Option：
```rust
pub fn generation_efficient(...) -> Option<Genome> {
    ...
    if fitness[order[0]].0 == 0 { None } else { Some(genomes[order[0]]) }  // 全灭返回 None，不掩盖死亡
}
```
调用方需处理 None；测试里 `.expect("不应灭绝")`。

全仓 182 测试 0 失败（cost_mainline 9 条 + 1 ignored bench）。

逐条裁决（PASS/FAIL）：
1. 存活下限 `s < max_ticks` 是否已封死「濒死未死」边界？还有没有其它泄漏？
2. 置换对照（反序 cost）是否已正确拆穿「cost∝order 同义反复」？断言 `>=3` 是否够（会不会又是放水）？
3. `Option<Genome>` 返回是否已诚实处理灭绝（不再掩盖真实死亡）？
4. 是否还有任何承重杀线未补，还是可以翻 PASS？

末行 VERDICT=PASS/FAIL。
