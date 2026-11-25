终审（我重新编译并实测跑过：cost_mainline 6 条全绿、cost_kill_line 1 条全绿、`--ignored` 墙钟 bench r=0.9918、全仓 166 通过 + 2 个 learned_agent WIP 失败）。逐条裁决如下。

1. **PASS** — cost-OFF 对照已等同 cost-ON 的选择循环。代码里两者同构：评分→排序→取 top32→亲代+变异；order 的突变在 `mutate` 内永远走 `-1/0/+1`（`rng.gen_range(0..=2)-1`），与 `delta` 无关，所以 cost-ON 的 `mutate(...,1.0)` 与 cost-OFF 的 `mutate(...,0.5)` 对 order 完全等价（delta 只扰动代谢/本能基因）。存活平坦（全部 200）下 `fitness_coupled` 全员同分，排序退化为纯 tie-break，正好等于「cost=0」。tie-break 诚实：每人每代独立 `gen_range(0..1e6)`，无「取前 32」的稳定偏置。两点非致命瑕疵照记：① 两条循环的 `delta` 数值不同（0.5 vs 1.0），虽不涉及 order 但严格说不是逐字节相同；② 断言阈值 `≥ o0-1`（=5）偏松，只能挡住「塌到 1」，挡不住「漂到 4-5」的轻度漂移。

2. **PASS** — 吸收边界确已消除。`generative_order_raw: u8`，`mutate` 内 `+(-1/0/+1)` 后立即 `clamp(1,8)`，`develop` 直接透传（无 round 半格）。平稳检验从 order=1 出发 10 万次变异、每阶占用 ≈1/8，这条直接针对「吸收会把质量堆在 order=1」设计，机制上成立。±0.02 的容差偏松（约 18σ），但足以捕获真实吸收（吸收会把 order=1 占用顶到 0.5 以上），故不算放水。

3. **PASS** — 计数口径已名实相符。`Mind.predict_calls: Cell<u64>` 在真实调用点打点：`counted_predict` 覆盖 predict，`perceive` 里对 `learn` 内部那次 `prediction_error→predict` 也手动 +1，账实一致；`fitness_efficient = predict_calls × cost_ops`，每次评估用新 `Mind`（count 从 0 起）无跨代累加。实测 7182→1197 恰为 6× 关系（=18→3），83.3% 自洽，原「2400→600 矛盾 75%」已消。残留的静态建模照记：`predict_cost_ops=3×order` 仍是模型化的单位成本，且实际 `predict` 多一次 `vn=current/100` 除法（真实 ≈3k+1，模型 3k）；又因存活平坦导致 predict_calls 恒为 399，故区分度本质上仍来自 3×order。这条由墙钟 bench r=0.9918 兜底，属「可接受的最小模型」，不构成杀线。

4. **PASS** — 收尾已补。DECISIONS.md 526–543 已追加 3 基因不变量、fitness 双路径、order 默认/发育/突变口径；墙钟 bench 已落地并实测 r=0.9918≥0.9；全仓 166 通过 + 2 个改动前就存在的 learned_agent 失败（仅依赖 soma，与本任务无关）。无剩余承重杀线。

VERDICT=PASS