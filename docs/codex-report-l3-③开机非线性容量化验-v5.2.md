审完。逐项结论与证据如下。

## K4-1：pilot 混入 —— 已修，实测到位

runner 聚合行现在是显式 `capdose-10[1-8].log` + `capdose-selfpair-*.log`，pilot 文件名不匹配任何一组，不再有 glob-all 入口。聚合器内 `if (seed==7) continue` 作为二道保险存在。我用真实 pilot 日志 + selfpair-201 混喂聚合器，输出与宣称完全一致：`NOTE: excluding pilot seed 7` + `0 treatment runs, 1 self-pair runs`，且 nt=0 时不崩溃。再压了一次「pilot + 8 个合成 treatment + 2 个 selfpair」的完整管线：正确输出 8 treatment runs，pilot 始终被排除，n=8 而非 9。pilot 日志确实是用当前代码重跑的——含 p1_drift/p2_drift 与 LAMBDA 行（旧代码无此字段），日志时间（1:23）晚于二进制（1:20），二进制又晚于源码（1:19），不存在「源码已修、产物未重建」。

## K4-2：p 统计量口径 —— 已修，含角落案例

awk 现在是纯符号计数：`pflip = Σ_{k=pos..n} C(n,k) / 2^n`。端到端实测：8/8 正 → 0.0039（1/256）；7/8 正 → 0.0352（9/256）；判定行 `p<0.05 & mean>0 & pos≥7` 与预注册 §1 逐字一致。我专门复现了 v5.1 报告里的分叉角落案例 D=[7×1, −4]：现在输出 p=0.0352、mean=0.375 → SUPPORT_H_cap，与预注册冻结的符号计数定义一致（旧版会给出 0.3906 → NOT_SUPPORTED），判诀分叉已消除。

## Q4 五项

模板物化到位。findings §0 与预注册 §6 逐行比对：模板 A–D 与禁词全表实质相同，唯一差异是预注册表头多一个元注解「findings 逐条对照」。v5.1 指出的三条缺失禁词（约 80% 功效、资源 regime 相同、同噪声实现）均已入表；findings 结果段为占位待填，符合「跑前写死、填数不改模板」。

P 场漂移到位。`run_arm` 新增 p1_drift/p2_drift（train/test P 场总量均值相对差，分母按 train 均值），DIAG 行输出；pilot 日志两臂均为 0.004/0.004；预注册 S5 已列入并写明产物来源（DIAG 的 p1_drift/p2_drift）。

λ 扫描到位。代码有 `LAMBDA scan sp10`（λ=0.1/1/10，两臂 + Δ，仅报告），pilot 日志实测 0.0323/0.0361/0.0038、0.0323/0.0361/0.0038、0.0323/0.0363/0.0040；预注册 S5 写明来源。注：修复说明里写「全为 0.0323/0.0361」，实际 λ=10 时 test=0.0363——只是描述里四舍五入的口径差异，Δ≈0.004 属实，不是冻结问题。

版本戳到位。预注册标题 v5.1、状态「待 codex 对 v5.1 PASS 后运行正式种子 {101..108}」、§7 评审指针指向 v5.1 报告；findings 头部标注 v5.1 冻结。全文已无「v5 PASS」「≥6/8」残留。

self-pair max 到位。awk 改为循环取真 max（smax），门判定 ≤0.005 不变。实测：|d|∈{0.004, 0.002} → max 0.004、K0 PASS；混入 0.006 → 正确报 `K0 FAIL self-pair seed ... |Delta_debias|=0.00600` 且 max=0.006。真实 self-pair-201 日志 Δ=0。

## 残留一致性扫描

无冻结级问题。三条非阻塞观察，不构成新设计变更：预注册 S5 的 MC_total 未写产物来源，但 `metabolic_capacity_nl`（探索 runner）确实输出 MC_total，且 S5 属「仅报告、不参与判定」；`codex-report-...-v5.2.md` 目前是 0 字节空文件，预注册 §7 指向 v5.1 报告，不受影响；awk 表头 `qmc_q` 一处拼写妆点。K0 各门方向已全部与预注册对齐（sat 差 ≥0.10 必过、alive 漂移 <15%、conv_res ≤0.05、taps/lr、self-pair ≤0.005）。

总评：K4-1、K4-2 与 Q4 五项全部到位，我独立实测的关键行为（pilot 排除、n=8、1/256、9/256、角落判诀、self-pair 真 max 与越界触发）与宣称一致。不放水的前提下无新增 FAIL 项。

VERDICT=PASS