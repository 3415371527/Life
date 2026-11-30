已核对源码 `src/cellflesh.rs` 与 `src/bin/cellflesh_invasion.rs`，数字本身（z=47.95/53.54、Wilson CI、N_e=92、6.36×）都能从代码复算，算术没问题。但三条 meta 论证都立不住。

**① fitness 轴 = R\***
- FAIL。`N∝1/T` 是 harness 账本恒等式：`INJECT_UNIFORM=0.02`→81.92/tick，`metabolic_cost=T×0.05`（`src/cellflesh.rs:36-40`、`src/bin/cellflesh_invasion.rs:18`）→ 平衡时 N=1638/T。代码甚至在 `src/bin/cellflesh_invasion.rs:247` 打印「应≈1638」——这是在校验守恒实现，不是在测生物学 fitness。N·T≈const 不能作为「R* 是 fitness 轴」的独立证据。
- 弃 r 是稻草人：`measure_growth_rate` 单种子（seed=0）、2000 tick、N>500 即截断（`src/bin/cellflesh_invasion.rs:150,245`），混入 500 种子能量+密度因子。真正的 growth-based fitness 应是入侵指数（稀有种在 resident 平衡态下的 per-capita 增长率），报告从未算它；「R* vs r」是假二分。
- 三个数据点区分不了 R* 轴：s∈{0,0.667,4.0}，任何 T 的单调函数（1/T、−T、T_r−T_i）给同一排序，且从未拟合 P_fix(s)。R* 没有被数据甄别出来。
- 「Kimura s」标签无验证：Moran(N_e=92) 给 P(mid)≈0.40、P(fit)≈0.80，扩散近似 0.74/0.9997，实测 0.829/0.993——都不对。s=0.667/4.0 只是 T 的换名。

**② N_e 分解**
- FAIL。消融不干净：`replicate` 在投放前仍要求 `has_empty`（occupied<4）并施加密度因子 `1+0.5·occupied`（`src/cellflesh.rs:118-129`）；`GLOBAL_DISPERSAL` 只改投放目标（`src/cellflesh.rs:369-379`）。所以「全局=无局部竞争」不成立，正是半局部。
- 6.36× 只是 P_fix(局部)/P_fix(全局)=0.0109/0.0017 的比值，无第一性推导；全局模式从未测 N（只跑 `p_fix::<PInvGlobal>`，`src/bin/cellflesh_invasion.rs:308`），588 未按 N(global) 归一，与局部 N=313 直接比是混口径。
- 分解自相矛盾：σ²=0.318 → N/σ²=984（`src/bin/cellflesh_invasion.rs:260`），不是 588；「欠离散↑到588」与自己 σ² 数打架，984→588 的差无人解释。代码自己的交叉验证打印「偏差≈969%→不一致」（`...:296`）。

**③ 词 vs 数残留**
- FAIL，四个点名项全在，另有两条。
- 6.36× 无推导；N·T 的 5% 偏差（1638 vs 1561/1576/1563）未做 metabolic/decay/饿死分解，Ledger 有 `injection/waste_heat` 却没用。
- mid 仍截断：fix=243/293 只报 `pf_low=0.8294`，coexist 被丢出分子；`pf_high` 算了不上报（`src/bin/cellflesh_invasion.rs:271-276`），非吸收 50/293、其中 co≈27/293≈9%，真值带约 [0.829,0.922]；Wilson CI 把非吸收当失败，低估不确定性。
- σ²↔N_e 公式缺失：「N/σ² 不适用」却没给替代的空间 coalescent 推导，N_e=92 纯经验。
- 「Kimura s」无验证（见①）；r(T) 单种子 n=1，无误差棒。

核心经验事实（有益入侵者固定、剂量单调、中性≈1/92）是扎实的，但三审点名要坐实的 meta 论证三条全部 FAIL。

VERDICT=FAIL