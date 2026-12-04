# 仪器 CAL 阈值冻结 · 两路合并稿

> 主路稿 `36-CAL-FREEZE-主路.md` + codex 独立稿 `/d/tmp/cal-freeze2.out`（`CAL-FREEZE-DESIGN=READY`）→ 合并。
> **核心分歧：主路取 `min(ε_inst, ε_sci)`，codex 判「不可取 min」。**

## 0. 分歧与裁决

| 议题 | 主路 | codex | 裁决 |
|---|---|---|---|
| `ε_time` 组合 | `min(ε_instrument, ε_scientific)` | **两数不可混成一个**：`ε_sci` 是科学允许上限，`ε_inst` 是仪器分辨力下限；**仅当 `ε_inst ≤ ε_sci` 才可估，判据用 `ε_sci`** | **codex**（主路的 `min` 会「制造必败」——把仪器噪声压到科学门以下，任何数据都过不了） |
| `k` 的确定 | 主路取 `k=10`，理由是「项数增 10 倍」 | **不拍脑袋**：分布自由容忍上界，`m=ceil(log δ/log p)`、`k=1`，最大次序统计量 | **codex**（主路 `k=10` 无统计依据） |
| `J_min` 耦合 | 主路判「耦合是对的，不解耦」 | **取决于 `ε_time` 语义**：若是测量分辨力则耦合合理；若是科学容差则须**解耦为 `ε_J^inst`** | **codex**（主路没区分两种语义） |
| `ε_grid` | 主路取 `1e-9`（「比实测大 6 个数量级」） | **不能从 `6e-15` 挑 `1e-12` 或 `1e-9`**——没有预先科学预算，两个数都没依据 | **codex**（主路是拍脑袋） |
| `CAL-CLAMP` | 主路判 `NOT-ESTIMABLE:needs-baseline-variability` | **同意 `NOT-ESTIMABLE`**，且**先查激活率/钳制方向/未激活样本逐位一致**再谈重标 | **一致，codex 更具体** |
| 冻结落盘字段 | 主路只写 `{id, value, source, status}` | **13 字段**：`value/formula/unit/source/sci_budget/instrument_floor/p/delta/m/C_hash/script_commit/protocol_hash/status/limits` | **codex** |
| C/V/E 用法 | 主路只说「C 段 pilot」 | **C 只生成候选，V 只做一次冻结验证，E 只在锁定+同候选双审 PASS 后生成/揭示**；阈值变更作废旧 V/E；**E 种子由锁文件哈希派生** | **codex**（「锁定先于评估」的可复算证据） |

## 1. 冻结的核心原则（两路一致 + codex 修正）

```
ε^sci  = 科学允许误差上限（由下游科学判据预先规定）
ε^inst = 仪器分辨力下限（由 C 段空载/合成样本标定）
判据用 ε^sci；仅当 ε^inst ≤ ε^sci 才可估
否则 NOT-ESTIMABLE —— 不取 min（制造必败），不取 max（偷偷放宽）
```

## 2. `ε_time` 的冻结程序

### 2.1 科学上限（先定，不看数据）
```
ε_time^sci = λ_E · ΔE_min
ΔE_min   = 最小科学意义的能量效应（来自目标文档，须人类确认）
λ_E      = 能量仪器误差配额（来自总误差预算，须在 CAL 运行前冻结）
```

### 2.2 仪器下限（C 段标定）
```
空载 C 段跑 m 个独立种子（m = ceil(log δ / log p)）
R_i = max( max_tick|r| , B_i )        // B_i = 舍入误差上界
ε_time^inst = k · max_i R_i ,  k=1    // 最大次序统计量
```
`p`（覆盖度）、`δ`（置信度）**须预先冻结**，例如 `p=0.95, δ=0.01 ⇒ m=90`。

### 2.3 冻结判定
```
若 ε_time^inst ≤ ε_time^sci  ⇒  ε_time = ε_time^sci（判据用它）
否则                          ⇒  CAL-ENERGY 判 NOT-ESTIMABLE
```

## 3. `J_min` 的解耦

```
ε_J^inst = C 段用已知真值的吞吐合成样本，按同一 (p,δ,m) 标定 |Ĵ−J| 的分辨力
J_min    = b_k / ε_J^inst
```
**只有**在线性同量纲且误差传播证明成立时，才允许复用 `ε_time^inst`。

**`0.06 / 0.14` 的实测值只能用于 V 段验证可估区间，不能反推阈值。**

## 4. `ε_grid` 的冻结程序

```
ε_grid^sci = λ_grid · Δ_grid^sci      // Δ_grid^sci 由下游判据规定
ε_grid^inst = 同一 (p,δ,m) 程序，对独立网格/种子/子步组合的 max_rel_dev 标定
若 ε_grid^inst ≤ ε_grid^sci ⇒ 冻结 ε_grid^sci；否则 NOT-ESTIMABLE
```

## 5. `CAL-CLAMP` 判 `NOT-ESTIMABLE`（两路一致）

**先查三件事**（codex 补充）：
1. 激活率：钳制实际生效的比例
2. 钳制方向：是否按预期拉向目标
3. **未激活样本是否逐位一致**（若不一致 ⇒ 实现有 bug）

**修正后必须用新的 C/V 重新标定**，不能沿用旧 pilot。

## 6. 冻结落盘（codex 的 13 字段）

```json
"instruments": {
  "CAL-ENERGY-εtime": {
    "value": null,
    "formula": "ε_time = ε_time^sci, 前提 ε_time^inst ≤ ε_time^sci",
    "unit": "无量纲相对残差",
    "source": "36/37 §2",
    "sci_budget": { "Delta_E_min": null, "lambda_E": null },
    "instrument_floor": { "p": 0.95, "delta": 0.01, "m": 90, "k": 1 },
    "C_hash": null,
    "script_commit": null,
    "protocol_hash": null,
    "status": "PENDING-CALIBRATION",
    "limits": "挡不住：agent 可改 p/δ/ΔE_min 重跑"
  }
}
```

**`value` 只能由冻结脚本生成**；`constants.lock.json` 同时锁定公式、参数语义、版本。

## 7. C/V/E 用法（codex）

```
C：只生成候选（阈值数值）
V：只做一次冻结验证
E：只在锁定 + 同候选 commit 双审 PASS 后生成/揭示
阈值任何变更 ⇒ 作废旧 V/E，要求新数据
E 种子由锁文件哈希派生 ⇒ 留下「锁定先于评估」的可复算证据
```

## 8. 诚实边界

- **本稿全部是程序，没有一个数值被冻结**。
- `ΔE_min`、`λ_E`、`Δ_grid^sci` 需要**人类或目标文档输入**，我不能自己定。
- `CAL-CLAMP` 判 `NOT-ESTIMABLE` 是两路一致，但**尚未执行三项检查**。
- 主路的 `k=10`、`ε_grid=1e-9` 已被 codex 驳回，**不采用**。
