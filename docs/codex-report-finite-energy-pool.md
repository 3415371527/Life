**① 根本张力诊断 — FAIL**
- 两条经验事实成立：子代继承空格蓄能 → r 被撑高 55%（`docs/PREREGISTRATION-L1-MINIMAL-CELL.md:125`）；child=0 修复后 P_fix 全臂 fix=0（`docs/PREREGISTRATION-L1-MINIMAL-CELL.md:151`）。
- 但「干净 r 需子代=0 / 入侵需子代继承 / 不可兼得」是伪二分。真正根因不是「子代有没有能量」，而是 **注入进空格使空格成了唯一能量库**：g=0.02 < m=0.05 时结构格净负，复制只能靠空格蓄能；1 格 invader ~0.30 正是这个 regime 的产物。
- 第三条路存在，而且就是你的方案 ②：子代起点能量由父代守恒转账（或结构格净正收入）供给，而不是继承空格蓄能。所以「两者不可兼得」被你自己的方案驳倒——诊断把「起点能量数额」和「起点能量来源」混为一谈了。

**② 重设计方案 — FAIL**
- 守恒算术对：父 −2.0，子 +1.0 结构 +1.0 能量，ΔT=0。
- 但 R 未冻结，方案不可判定。CHILD_ENERGY=1.0 在 R<m 下不能让子代建群：1.0 在 D=0.5 下一 tick 就被扩散摊薄一半（keep=0.5），随即衰减到 ~0.3 环境水平，永远到不了复制门槛 1.0（`crates/cellflesh-substrate/src/lib.rs:48`）。「够活过代谢」≠「能复制建群」。
- 建群靠的是 per-capita 净收入（R≥m 或共享池分账），不是一次性嫁妆。R≥m 时 child=0 本身就能活，CHILD_ENERGY 多余；R<m 时 1.0 又不够。嫁妆要么多余、要么不够。
- 实现级 bug：`replicate` 只 gate `threshold.max(1.0)×density`，harness 现只扣 `REPLICATION_COST`（`crates/cellflesh-harness/src/lib.rs:251`）。你改扣 1.0+CHILD_ENERGY 后，balance∈[1.0,2.0) 的父代会过检却被扣成负能量——守恒总量仍平，但单格能量为负、无钳制。CHILD_ENERGY 必须并入 gate 条件并写进预注册。
- 「注入只给结构格」⇒ 总收入 ∝ N ⇒ 承载量退化成空间/衰变，丢掉共享有限池的资源竞争，入侵 assay 的饱和 N≈313 语义被改掉。空格在扩散下也不是「≈0」（有结构邻居流入），落地仍需 zero 目标格残留（`crates/cellflesh-harness/src/lib.rs:253` 已有）。

**③ 更简 — FAIL（字面）/ 方向 PASS**
- 字面「不注入 + 总量固定 + 代谢从总量扣」自相矛盾：总量既固定又被代谢扣除 → 无稳态 → 必灭绝，做不了饱和 resident 的入侵/固定实验。
- 正确且更简的是：**固定总注入进共享池、只分给结构格（如 R_tot/N），空格不拿不存；代谢从格扣；复制=父代守恒转账**。这同时给干净 r、有限资源承载量、可入侵。最简可再省掉 CHILD_ENERGY：只做「注入只给结构格 + R>m + child=0」。

**④ 会否弄脏 r — PASS**
- 不会，前提三条：CHILD_ENERGY 真从父代扣（守恒转账）、目标格残留 zero、空格不注入。CHILD_ENERGY 是复制成本，只会压 r 不抬 r；原 55% 的免费环境补贴通道（空格无限蓄能→子代白拿）已被关闭。

VERDICT=FAIL