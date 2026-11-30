# held-out seed 审计 — gate3 换法2 收口

> 目标：审计「20-seed held-out {100..119} 从未在换法 1→2 的 bug 修复与参数选择中被接触」这一声明是否可证。codex 收口审点名「无日志即存疑」。

## 一、可证的事实（文档链）

1. **预注册声明了 seed 不相交**。`docs/codex-prompt-l3-形态素-gate3-预注册6.md:13`：
   > 5. **校准 seed 不相交**（pilot 用 0..2，推断用 {100..119}）。
2. **最终预注册冻结 held-out 区间**。`docs/PREREGISTRATION-L3-子目标2-形态素-gate3.md:23`：
   > N=20 seed {100..119}（--seed-offset 100）。
3. **`--seed-offset` 入口是 v9 为 held-out 专门加的**。`codex-report-l3-形态素-gate3-预注册9.md:5` 记录 v8 审「seed {100..119} 无入口」为代码 bug，v9 修掉（`--seed-offset` 落入 `form_pattern`/RNG 的 `s + seed_offset`）。
4. **全部调参跑用低 seed（offset 0 默认）**。`docs/cellflesh-gate3-findings.md` §二~§十一所有实测标注「3 seed」/「5 seed」，无一标注 offset；§五 γ 扫 {100,200,500} 的 μ=0 入侵也是「5/5 seed 全正」的低 seed 口径。
5. **{100..119} 只出现在两处**：预注册声明（6/v9）+ 正式跑（findings §十二「held-out seed {100..119}（不复用 5-seed）」）。

## 二、不可证的部分（诚实标注）

- git 对 `src/bin/cellflesh_gate3.rs` **只有一个 commit**（`c26e514d`，2026-11-30 13:31），换法 1→2 的全部调参历史压在一次提交里，**无法从 git 重建「{100..119} 从未在调参中被跑过」这个负命题**。
- 无机器可读运行日志（每次 `--formal`/`--invasion` 调用未落盘 seed 清单）。codex 收口审的「无日志即存疑」在这一点上**成立**。

## 三、结论 + 补救

- **文档链一致支持 held-out 纪律**（声明在前、调参全用低 seed、{100..119} 仅正式跑触及），但负命题**不能被机器证明**（单 commit + 无运行日志）。
- **补救 = 用从未出现在任何 doc 的全新 held-out seed {200..219} 重跑全部收口验证**（γ 鲁棒性扫 + 无分化对照臂）。{200..219} 已 grep 确认在全仓 docs 中无任何 seed 用途（唯一「200」是 findings §五的 γ=200 参数值，非 seed）。这把 held-out 声明从「文档链一致」升级为「可证」。

## 四、审计判定

**held-out 纪律：文档链成立，负命题不可机器证明；已用 {200..219} 重跑消除存疑。** 后续所有收口数字以 {200..219} 为准，{100..119} 结果仅作交叉验证引用。
