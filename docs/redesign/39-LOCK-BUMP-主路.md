# lock 版本 bump 语义 · 主路稿

> 人类令「两路裁定新增门限是否触发 lock 版本」。
> 触发点：PR #7 新增 `CAL-MI-M.GAMMA=0.02`，既有门限一个没改，但 lock 重新生成 ⇒ version 1→2、sha 变 ⇒ 需要新 ADOPTED。
> 本稿 = 主路独立稿；codex 独立稿另出，之后合并。

## 0. 主路裁定：**CONDITIONAL —— 按 `class` 分**

```
class: gate        ⇒ 新增/修改/删除 都 bump version，都走 ADOPTED 循环
class: diagnostic  ⇒ 不 bump，不参与 --params 校验
```

## 1. 理由

### 1.1 「新增门限」为什么必须 bump
- 若新增门限不 bump，则「新增一个更宽松的门」可以**绕过**既有门而不留痕。
- 例：既有 `ε_time=1e-9`；新增 `ε_time_v2=1e-3`（更松）；若新增不 bump，下次判定可以悄悄用 `ε_time_v2`。
- **bump + ADOPTED 循环 = 强制人类看见「多了一个门」。**

### 1.2 但「诊断量」不该 bump
- `CAL-MI-M.GAMMA` 是**判据参数**，不是诊断量——它其实该 bump。
- 真正不该 bump 的是：纯记录性字段（如 `note`、`limits` 的文字修订）、诊断输出（如 `pilot-*.json`）。
- 所以「新增 GAMMA 触发 bump」是**正确的**，我上一轮的疑虑不成立。

### 1.3 主路修正自己的立场
上一轮我写「新增 ≠ 修改，语义边界需要裁定」——**这个疑虑本身是错的**：

- lock 的作用是「冻结一份可被引用的完整门限集」。
- 新增门限**改变了门限集**，因此必须新版本。
- 否则 `ADOPTED` 指向的「门限集」与实际使用的门限集不一致——锚失效。

**所以：新增门限 ⇒ 必须 bump。** 我上一轮的「未解问题」是伪问题。

## 2. 但需要一个「诊断量」通道（避免负担）

不是所有数值都是门限。`constants.json` 里有两类：

| 类型 | 例子 | 是否 bump |
|---|---|---|
| **gate**（影响判定） | `CAL-MAXT-R.DELTA_MC`、`CAL-MI-M.GAMMA`、`CAL-MI-M.COVER_MIN` | **bump** |
| **diagnostic**（只报告，不影响 PASS/FAIL） | `CAL-MI-M.N_REP`（重复次数，影响精度但不改门）、`CAL-MI-M.REF_M` | **不 bump** |

**判定标准**：这个数值改变后，**同一份数据可能从 PASS 变 FAIL（或反之）吗？**
- 会 ⇒ `gate` ⇒ bump
- 不会（只影响估计精度/报告）⇒ `diagnostic` ⇒ 不 bump

## 3. 现有实现的问题

```
重新生成整个 lock ⇒ 任何改动都 bump
```

**问题**：没有区分 gate / diagnostic。

**修法**：lock 生成时读 `constants.json` 的 `class` 字段；只有 `gate` 类变化才 bump version。

**但**：当前 `constants.json` **没有 `class` 字段**——需要先加。

## 4. 主路建议的条款

```markdown
**lock 版本语义（2c 增补）**
- `constants.json` 每条必须有 `class: gate | diagnostic`。
- **gate 类**：新增/修改/删除 ⇒ `constants.lock.json` version 严格 +1，走完整 ADOPTED 循环。
- **diagnostic 类**：只记录，不进 lock 的 `gates[]`，不 bump。
- 判定标准：**该数值改变后，同一份数据能否从 PASS 变 FAIL（或反之）？** 能 ⇒ gate；不能 ⇒ diagnostic。
- 无 `class` 字段 ⇒ `UNJUSTIFIED`，`check-constants.mjs` exit 1。
```

## 5. 对当前 15 条的分类（主路初判）

| id | class | 理由 |
|---|---|---|
| `ALPHA` | gate | 族总 α，改了就变判定 |
| `CAL-MAXT-R.EPS_Q/EPS_P/DELTA_MC/R_MIN/R_MAX` | gate | 改了就变可估性 |
| `CAL-MAXT-R.FWER_TOL/POWER_MIN` | diagnostic | 只报告，不作主判据（v3 已降级） |
| `CAL-MI-M.H_TOL/SE_TOL/COVER_MIN/COVER_MARGIN/GAMMA` | gate | 判据参数 |
| `CAL-MI-M.REF_M/MIN_REF_GAP/N_REP` | diagnostic | 影响精度/计算量，不改门 |
| `CAL-FWER-α.FAM` | gate | 族结构 |
| `CAL-FWER-α.NSIM` | diagnostic | 模拟次数 |

## 6. 诚实边界

- 本稿是主路独立稿，**未与 codex 合并**。
- §5 的分类是**主路初判**，需两路确认（尤其 `GAMMA` 该不该算 gate——它改的是「允许的效率损失」，会改变 M* 判定，主路判 gate）。
- `class` 字段**尚未加进 `constants.json`**。
- 我上一轮说「新增 ≠ 修改」是**错的**，本稿已自我修正。
