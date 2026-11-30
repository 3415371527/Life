你是对抗评审（第二路）。不放水。这是 L2 后续阶段 **#1：K=4 级联（子代能量规则）** 的预注册一审。只审：①子代能量分裂机制是否「最高上限」、②放哪层（harness Params 常量 vs substrate 返回 child_energy）、③守恒推导、④确定性轨迹 `[1,3,3,1]` 重放对不对。逐条 PASS/FAIL，末行 `VERDICT=PASS/FAIL`。

规格 `docs/PREREGISTRATION-L2-级联-K4.md`（v1）。

# 关键代码现状（真实，逐条）

- `substrate::replicate(parent, genome, nb, balance) -> Option<Offspring>`：检查 `balance >= max(threshold, REPLICATION_COST=0.1)`，返回 `Offspring { genome, state }`（state = differentiate(genome, parent)）。**不做能量算术**（balance 是密封 newtype 只读）。
- `harness` 复制结算：`grid.energy[parent] -= REPLICATION_COST(0.1)`；`ledger.waste_heat += grid.energy[target]`（目标空格能量→废热）；`grid.energy[target] = 0.0`（子代能量 0）；`grid.state[target] = off.state`。
- `Params` 关联常量：GRID/R_INJECT/R_DECAY/D/MU/INJECT_UNIFORM(default 0)/INJECT_TOTAL(default 0)/GLOBAL_DISPERSAL(default false)。
- 守恒量 = Σ energy + Σ structure×0.1；`assert_flow_balance` 每 tick 断言 Δ == 注入−废热（相对 1e-9）。
- snapshot：z-major 顺序、first_empty n→s→e→w；代谢/衰变/突变/扩散/注入全 0（L2Dev params）→ 全确定。

# 我的方案（待审）

- `Params::CHILD_ENERGY_SPLIT: f64 = 0.0`（默认 L1）。harness：`end = (E−0.1)*split; parent −= 0.1+end; child = end`。
- split=0.5 对称分裂，种子 T0 能量 1.0 → 3 tick 达 K=4，type_counts `[1,3,3,1]`（8 格稳定）。
- 三臂：G_diff(0xF9)→[1,3,3,1] K=4；G_ko(0xE4)→[8,0,0,0] K=1；G_alt(0xC3)→[1,0,0,7] K=2。
- 守恒：Δ=−E_empty（空格能量进废热），对任意 split 成立。

# 请判（prereg §5 四问）

1. 子代能量分裂（对称 0.5）vs 注入（INJECT_TOTAL 环境源），哪个更贴「单种子→多细胞发育」、是「最高上限」？分裂会引入「每代能量减半」的指数衰减，这是要的（自然停止）还是缺陷？
2. `CHILD_ENERGY_SPLIT` 放 harness Params 常量（固定物理）对吗？还是该由 substrate 的 replicate 返回 child_energy（「生命」逻辑）？源头保护该审哪层、冻结什么？
3. 守恒推导 Δ=−E_empty 对吗？有没有漏的能量通道（比如 split 导致父代能量为负的边界）？
4. `[1,3,3,1]` 的确定性轨迹重放对不对？snapshot z-major + first_empty n→s→e→w 的顺序坑我踩对了吗？
5. 有没有新的过度声称或「只写词没写数」？

VERDICT=
