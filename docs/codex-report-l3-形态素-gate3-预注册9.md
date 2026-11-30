1. **部分闭合，但判死门无数字、砍而未删** — 入侵 Δf 判死门结构上恢复（`--invasion` 分支 + `set_mutation_enabled(false)` + `steps=0` 冻场，`src/bin/cellflesh_gate3.rs:118-140`），但「Δf 干净值正在重跑回填」意味着该门当前仍是空的，`codex-report...9.md` 是 0 字节；且 `seed_mixed` 是 50:50 混播竞争，不是「入侵/稀有型固定」。K-G3-5 从杀线移除成立，但 `--freeze` 分支仍留在 `src/bin/cellflesh_gate3.rs:145-177`，「已砍」名实不符，保留了一个未定论路径。

2. **FAIL** — 置换 null 只存在于预注册文本，代码零实现。`uopt_match_frac` 只返回单值（`crates/cellflesh-harness/src/lib.rs:766`），全仓无 R=10000、无 99 分位、无 μ=0 `tot=0` 对照执行路径；`tot==0` 直接硬编码返回 0.5（`crates/cellflesh-harness/src/lib.rs:783-784`）。概念上「置换 null 吸收门控窗几何抬高」也不成立：置换 null 条件化在门控产生的活格集合上，测到的恰是门控排序本身，并不吸收门控过程的机械抬升。

3. **FAIL** — 定义方向对了（同场不同 RNG 流确实是路径依赖），但代码跑不了。(a) `mean_uopt` 只逐点打印（`src/bin/cellflesh_gate3.rs:204-209`），「[5000,20000] 位移>0.05、16/20」无聚合判定器；(b) 主循环 RNG 与场 seed 同源耦合 `SplitMix64::new((s+seed_offset)+0xABCD)`（`src/bin/cellflesh_gate3.rs:182`），没有「同场 seed + 5 个不同 RNG 流」入口。且 0.08 阈值无 pilot 锚定——pilot 的 SD=0.255 是场 u 的 SD，不是跨流 `mean_uopt` SD。

4. **代码 bug ①-⑤ 基本闭合** — `mutate` 早退（`crates/cellflesh-harness/src/lib.rs:126`）、`effective_mu`（`...:129`、`...:1151`）、`--seed-offset`/`--report-every`（`src/bin/cellflesh_gate3.rs:111-112`）、K1 每 tick 断言（`...:426`）与 K6 分离都属实。但 v8 点 5 还含「K-G3-1 f(u_opt) 无扫描路径」，v9 未修：gate3 仍无任何 f(u_opt) 景观计算，K-G3-1 还是纸面前提。

5. **仍欠账** — ① 四个门的统计判定器（match_frac 置换 null、K-G3-4(b) 多流、N=20 计数聚合、K-G3-1 景观扫描）全部无代码，report9 空，杀线只能手算；② Δf 与 K6 heredity 均「回填中」无数字；③ K6≥0.8 近真空：`phenotype_key` 把 u_opt 压到 2bit（4 级），byte8 单 bit 翻转多数不变 key，μ=0.01 下 heredity≈0.98，恒过；④ 0.05/0.1/0.08 阈值仍无锚定，0.08 尤其无 pilot 依据，0.05 恰卡在 pilot 最小位移 0.06 下方，有卡线嫌疑；⑤ 「入侵」实为混播竞争、`--freeze` 残留与「已砍」矛盾、`tot==0→0.5` 硬编码基线。

VERDICT=FAIL