已完成对抗评审。核对了 `cellflesh_invasion.rs`、三个 `cellflesh-*` crate、`git diff`、预注册审计日志（`PREREGISTRATION-L1-MINIMAL-CELL.md` §8–§29）以及 `target/release` 里的 `_check_n/_check_turnover/_check_pool` 探针输出。

**① 六条杀线是否都闭环** — FAIL
- K1 流量平衡 — **PASS**。`conserved` Kahan 求和 + `assert_flow_balance` 相对 1e-9、逐 tick 断言，能量/结构各通道守恒自洽（`crates/cellflesh-harness/src/lib.rs:331` 死亡释放结构能之外的细胞能保留给邻居，守恒仍成立）。扣分项：闭环文档没报任何“实际最大残差”，只有机制描述。
- K5 选择压（fitness=R* 代谢率）— **FAIL**。探针 `_check_turnover` 显示修复后 `N·m≈38.7/39.4/39.7`（m=0.05/0.15/0.30），`N∝1/m` 只近似成立且低 m 端仍有 3% 缺口未分解；但这些数没写进闭环，主 bin 还在打印旧口径 `应≈ 注入/1 = 81.92`（`src/bin/cellflesh_invasion.rs:290`，实际 `INJECT_TOTAL=40`）。更硬的问题：“fitness=R*”与预注册自身 §9/§14 的结论“无单一 fitness 轴，fitness=净复制率 r 的涌现量”直接矛盾。
- K6 遗传性 — **PASS**。`phenotype_key` 全性状（阈值+代谢+复制标志）+ μ=0.5 破继承对照测试都在。
- K-I1 中性基线 — **FAIL**。`1/N=0.0075` 落在 Wilson CI `[0.0076,0.0150]` 下界之外，违反预注册判据“1/N ∈ CI”。
- K-I2 选择放大 — **PASS**。z=24.74 可复算（0.29 vs 0.0107，pooled z≈24.7），`P_fix=0.29≥0.2`。
- K-I3 剂量响应 — **FAIL**。mid vs fit 的 `P_est` 差 0.02 < SE≈0.027（n=300），二者统计不可区分；“单调”实际只是“中性 < 一个有益平台”，不是三级梯度。

**② 两个关键修复** — FAIL
- `DENSITY_COST→0` — **PASS**。`crates/cellflesh-types/src/lib.rs:26` 已置 0，根因证据链自洽；`_check_turnover` 实测周转恢复（m=0.30 下 2000 tick 复制=268>0，N·m≈39.7），真修复。注意：死亡能量释放（`crates/cellflesh-harness/src/lib.rs:333`）是同期第二个关键改动，但“两个关键修复”没给它署名。
- K-I3 改 `P_est` — **FAIL**。`P_est`（建立概率）与 `P_fix`（固定概率）是不同问题：`P_est` 是有限窗口内“达到≥10格”的暂态事件，受 `T_comp` 截断（同口径下中性 `P_est` 从 n_comp=20万 的 0.061 升到 100万 的 0.0727），不能直接替换吸收态的 `P_fix`。这是在 `P_fix` 单调失败（0.2967>0.2900）之后换判据，且 n0=10 无任何敏感性扫描。

**③ K-I1 边缘怎么判** — FAIL
- “1.4× 是噪声”不成立：founder 测试 27/3000=0.0090 与 full run 32/3000=0.0107 合并为 59/6000=0.0098，对 1/133 的 z≈2.1、p≈0.036，仍显著偏高。
- founder 能量在理论上已被排除（中性谱系频率是鞅 → 随机翻必为 1/N）；真问题没解决：应测每种子“入侵时刻 N 的分布”并用 `E[1/N_t]`（谐平均）作基线，而不是 `1/mean(N)`。
- 判决恰在刀刃上：N=132 时 1/N=0.00758 进 CI，N=133 时 0.0075 出 CI——基线 ±1 个细胞就翻转 PASS/FAIL，说明不是“多跑种子压窄 CI”能了结，而是 N 口径本身没钉死。

**④ 残留（只写词没写数）** — FAIL
- `n0=10` 无依据、无扫描；`P_est` 截断依赖 `T_comp`。
- K-I1 的 `1/N` 用 `1/mean(N)`，不是入侵时刻谐平均 `E[1/N_t]`。
- 中性 `P_est=0.073 vs 1/10` 的偏差被写成“空间低于 well-mixed”，但主因是有限窗口截断（0.061→0.0727 随 T_comp 上升），“7.4 SE”是拿截断值算的，站不住。
- `src/bin/cellflesh_invasion.rs:268` 与 `:302` 仍写“阈值固定 5.0”（实际 0.2）；`:290` 仍写 81.92（实际 40）。
- `docs/codex-report-l1-closure.md` 是空文件（0 字节），闭环报告本体没写。

VERDICT=FAIL