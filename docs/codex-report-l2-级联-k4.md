逐条核对完代码后，给出二审（不放水）结论。关键代码核实结果：`substrate::replicate` 确实不做能量算术（`crates/cellflesh-substrate/src/lib.rs:48`），harness 结算在 `crates/cellflesh-harness/src/lib.rs:296-300`，守恒在 `:141`/`:155`，快照 z-major 在 `:265-272`，`first_empty_neighbor` n→s→e→w 在 `:101`，`DENSITY_COST=0.0` 在 `crates/cellflesh-types/src/lib.rs:63`。

**① 机制（split vs 注入）— PASS**
- 对「单种子→多细胞发育」这个目标，分裂是正确选择：系统闭合（无新能量源、守恒不变）、贴细胞分裂（胞质分割）、生长自然终止（有限身体）。注入 `INJECT_TOTAL` 是环境外源补贴，不是「发育」，且会重新打开项目已否掉的「环境蓄能→污染 r」通道，也不自限（会长到填满 GRID）。
- 「每代能量减半」是**特性不是缺陷**：它是自然停止的来源。但这是**调参出来的停止**（E=1.0 / threshold≈0.1 / split=0.5 三者耦合，恰好 3 代：1.0→0.45→0.175→0.0375）。规格 §3 钉死了数字，诚实度够；但冻结前应把「K=4 是特定参数配置，非对扰动稳健的涌现性质」写进诚实边界，避免读成通用发育机制。

**② 放哪层 — PASS**
- `Params::CHILD_ENERGY_SPLIT` 放 harness 正确：它是固定物理（与 `D/μ/INJECT_*` 同类），不是 byte6/byte7 编码的生命逻辑。`substrate::replicate` 返回 `Offspring{genome,state}`（`crates/cellflesh-types/src/lib.rs:151`），不应返回 child_energy，否则 substrate 开始做能量算术，破坏 K0a/K0b 分层。
- 冻结项应钉死：① `Params::CHILD_ENERGY_SPLIT` 常量；② `substrate::replicate` 签名不变；③ types crate 不新增能量 API。
- 一个必须点破的表述：`CellBalance(pub f64)` 是**公开字段**（`crates/cellflesh-types/src/lib.rs:146`），substrate 靠 `&CellBalance` 借用约定「只读」，**不是类型级密封**。真正的源头保护要 `private + 只读 accessor`。当前实验沿用既有约定没问题，但别在规格里写「密封 newtype」——这句不准确。

**③ 守恒 — PASS**
- 推导对：前 `E + 0.1 + E_empty`，后 `(E−0.1−end)+0.1+end+0.1 = E+0.1`，Δ=−E_empty；与 `conserved`（结构按 0.1 计入）+ `assert_flow_balance(expected = 注入−废热)` 完全对齐。L2Dev 下四条通道（注入/扩散/代谢/衰变）全 0，无漏项。
- 负能量边界：split∈[0,1] 且 precondition `E≥max(threshold,0.1)` ⇒ `E−0.1≥0` ⇒ 父代 `(E−0.1)(1−split)≥0`、子代 `end≥0`，安全。split>1 或 <0 会出负能量，而 trait 不约束。冻结前加 `debug_assert!((0.0..=1.0).contains(&P::CHILD_ENERGY_SPLIT))` 或显式写「仅支持 [0,1]」。

**④ 轨迹 [1,3,3,1] — PASS**
- 逐 tick 重放与真实代码语义一致，顺序坑踩对了：
- tick1 `T0(3,3) E1.0 → end=0.45`，n=(3,2) 空 → T1 落 n；tick2 快照 z-major 使 `T1(3,2)` 先于 `T0(3,3)`，T0 因 n 被占改走 s=(3,4)；tick3 再分 4 次，终态 `T0×1(3,3)、T1×3{(3,2),(3,4),(4,3)}、T2×3{(3,1),(4,2),(3,5)}、T3×1(3,0)` = `[1,3,3,1]`，K=4。
- 三个关键点都正确：`idx=x + z*GRID` 的 z-major；n=z−1/s=z+1/e=x+1/w=x−1；快照排除本 tick 新子代、代谢（m=0）先于复制无副作用。tick4 全 0.0375 < need(=0.1000000023，阈值 round 后) → 停，8 格稳定。
- 三臂数值也全部复核正确：G_ko(0xE4 恒等)→`[8,0,0,0]`、G_alt(0xC3 即 [3,0,0,3])→`[1,0,0,7]` K=2。

**⑤ 过度声称/数字 — PASS（1 处冻结前必改）**
- 数字齐、无「只写词没写数」；「逐 bit 相同」成立（split=0.0 ⇒ `(E−0.1)*0.0` 精确为 0，`REPLICATION_COST+0.0` 与 `REPLICATION_COST` 同位，且新常量带默认值不破坏既有 `Params` impl）。
- 必改一处：§2.1 的结算片段省略了 `ledger.waste_heat += grid.energy[ci]` 这一行。守恒推导（Δ=−E_empty）依赖它，冻结前必须把完整结算（含废热行、且 `child_endowment` 必须在父代扣减前读取）逐字写进规格，否则实现者按片段照抄会漏账。

VERDICT=PASS