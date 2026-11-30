# PREREGISTRATION — L2 级联 K=4（子代能量规则）v1

> L2 第一实验已收口（K=2，见 `PREREGISTRATION-L2-MULTICELLULAR.md` v4 + `L2-多细胞发育-结论.md`）。
> 本文件是 L2 后续阶段 **#1：K=4 级联**——让单种子跑通全 4 态分化（T0→T1→T2→T3）。
> 根因：第一实验子代能量=0 → 只有种子复制 → 只触发 entry0。要级联，子代必须有能量。冻结前送 codex 审。

## 1. 目标

单种子 T0 → 多细胞体 S={T0,T1,T2,T3}（K=4），全 4 态分化程序由**仿真**验证（非仅单元测试）。

## 2. 设计（子代能量规则）

### 2.1 核心改动：`Params::CHILD_ENERGY_SPLIT`

```rust
pub trait Params {
    // ... 现有字段 ...
    /// 子代能量分裂比（L2 K=4 级联）：child_endowment = (parent_energy - REPLICATION_COST) * CHILD_ENERGY_SPLIT。
    /// 0.0 = L1 行为（子代能量 0）。0.5 = 对称分裂（子代得父代付成本后剩余的一半）。
    const CHILD_ENERGY_SPLIT: f64 = 0.0;
}
```

harness 复制结算（替换 `grid.energy[ci] = 0.0`；**完整结算，逐字**）：

```rust
// 注意：child_endowment 必须在父代扣减前读取（用扣减前的 grid.energy[i]）。
let child_endowment = (grid.energy[i] - REPLICATION_COST) * P::CHILD_ENERGY_SPLIT; // 仅支持 [0,1]
grid.energy[i] -= REPLICATION_COST + child_endowment;   // 父代付结构 + 子代能量
ledger.waste_heat += grid.energy[ci];                    // 目标空格能量 → 废热（守恒 Δ=−E_empty 依赖此行，勿删）
grid.energy[ci] = child_endowment;                       // 子代得 endowment（split=0 → 0，同 L1）
```

约束：`CHILD_ENERGY_SPLIT` 仅支持 `[0,1]`，实现加 `debug_assert!((0.0..=1.0).contains(&P::CHILD_ENERGY_SPLIT))`。

### 2.2 守恒（不变式，对任意 split 成立）

- 前：父代 E + 结构 0.1 + 目标空格 E_empty。
- 后：父代 (E−0.1−end) + 0.1 + 子代 (end + 0.1) = E + 0.1。
- Δ = −E_empty（目标空格能量进废热，同 L1）。K1 流量平衡不被破坏。

### 2.3 向后兼容

`CHILD_ENERGY_SPLIT = 0.0`（默认）→ end=0 → 父代只付 0.1、子代能量 0，**与 L1 逐 bit 相同**。L1 入侵/扫描实验零改动。

## 3. 确定性轨迹（split=0.5，种子 T0 能量 1.0，阈值 ≈0.1，成本 0.1，代谢/衰变/突变/扩散/注入全 0，GRID=7）

| tick | 动作（快照 z-major + first_empty n→s→e→w）| 身体 |
|---|---|---|
| 1 | T0(3,3) E1.0 → end=0.45，子代 T1 落 n=(3,2) | T0,T1（2 格，K=2）|
| 2 | T1(3,2) E0.45 → T2 落 n=(3,1)；T0(3,3) E0.45 → T1 落 s=(3,4) | T0,T1×2,T2（4 格，K=3）|
| 3 | T2(3,1)→T3 落 (3,0)；T1(3,2)→T2 落 (4,2)；T0(3,3)→T1 落 (4,3)；T1(3,4)→T2 落 (3,5) | T0×1,T1×3,T2×3,T3×1（8 格，K=4）|
| ≥4 | 全格能量 0.0375 < 0.1，无复制 | 稳定 8 格 |

**K=4 由 tick 3 到达，tick ≥3 稳定**。type_counts = `[1,3,3,1]`。

## 4. 杀线（三臂，全确定、cargo test）

| 基因组 | byte6 | split=0.5 后 type_counts | K |
|---|---|---|---|
| G_diff | 0xF9 `0→1,1→2,2→3,3→3` | `[1,3,3,1]` | 4 |
| G_ko | 0xE4 `恒等` | `[8,0,0,0]` | 1 |
| G_alt | 0xC3 `0→3,1→0,2→0,3→3` | `[1,0,0,7]` | 2 |

- **检验①（级联）**：G_diff → K=4 且 S={T0,T1,T2,T3}（`[1,3,3,1]`，全 4 态由仿真触达）。
- **检验②（敲除）**：G_ko → K=1（`[8,0,0,0]`）。
- **检验③（非单调）**：G_alt → K=2（`[1,0,0,7]`），证明 T3 自维持（entry3=3）、类型 ≠ 代际编号。
- **检验④（守恒）**：split=0.5 下 K1 流量平衡每 tick 成立（复用现有断言）。

## 5. 诚实边界（codex 一审点名）

1. **K=4 是特定参数配置，非对扰动稳健的涌现性质**：E=1.0 / threshold≈0.1 / split=0.5 三者耦合恰好 3 代（1.0→0.45→0.175→0.0375）。这是「能级联」的一个点，不是「级联必然涌现」的通用机制。
2. **「密封 newtype」措辞不准确**：`CellBalance(pub f64)` 是公开字段，substrate 靠 `&CellBalance` 借用约定「只读」，非类型级密封。本层沿用既有约定，不声称类型级密封。

## 6. 送审问题

1. **机制**：子代能量分裂（对称 0.5）是「最高上限」的选择吗？还是该用注入（环境能量源，复用 INJECT_TOTAL）？分裂的生物学忠实度 vs 注入的简洁度，哪个更贴「单种子→多细胞发育」？
2. **放哪**：`CHILD_ENERGY_SPLIT` 放 `Params` 关联常量（harness 固定物理）对吗？还是该由 substrate 的 replicate 返回 child_energy（「生命」逻辑）？源头保护该审哪个层？
3. **守恒**：Δ=−E_empty 的推导对吗？有没有漏掉的能量通道？
4. **杀线**：`[1,3,3,1]` 的确定性轨迹我重放的对吗？有没有 snapshot/first_empty 顺序的坑我没踩到？

VERDICT=
