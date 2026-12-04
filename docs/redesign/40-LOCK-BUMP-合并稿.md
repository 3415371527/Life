# lock 版本 bump 语义 · 两路合并稿

> 主路稿 `39-LOCK-BUMP-主路.md` + codex 独立稿 `/d/tmp/lock-bump2.out`（`LOCK-BUMP=CONDITIONAL`）→ 合并。
> **两路结论一致：CONDITIONAL —— `gate` 类 bump，`diagnostic` 类不 bump。**

## 0. 两路对照

| 议题 | 主路 | codex | 裁决 |
|---|---|---|---|
| 新增 gate 是否 bump | **是**（自我修正：上一轮「新增≠修改」是错的） | **是**，理由更强：**新增门会改变判定语义**（可能替代/旁路旧门） | **一致** |
| diagnostic 免 bump | 是 | 是，但**必须与门隔离**：不进 `gates[]`、不影响 PASS/STABLE/官方标定/采纳/任何控制流 | **codex 更严**（主路只说「不 bump」，没说「不得影响判定」） |
| 防绕过 | 未展开 | **检查器须验证既有门的 id/value/direction/limits 完全不变、不得删除**；第二路审新增门的全部引用 | **codex 补充** |
| 「任何 lock 改动都 bump」是否过度 | 主路认为过度 | **对门集合不过度，反而最简单可靠**；过度的是「诊断量也被迫进 lock」 | **codex 更准** |
| 官方标定何时可用 | 未明确 | **只认 ADOPTED 链中哈希匹配的已合入快照**；新 gate 合入后、未被后续 ADOPTED 记录前 ⇒ 标「开发中」，不得产出官方 PASS/STABLE | **codex 补充** |

## 1. 冻结条款（可直接写进 AGENTS）

```markdown
**lock 版本语义（2c 增补，两路裁定 2026-12-04）**

`constants.json` 每条必须有 `class: gate | diagnostic`。判定标准：
**该数值改变后，同一份数据能否从 PASS 变 FAIL（或反之）？** 能 ⇒ `gate`；不能 ⇒ `diagnostic`。

- **`gate`**：新增 / 修改 / 删除 ⇒ `constants.lock.json` 的 `version` 严格 +1，
  并完成完整 ADOPTED 循环（开 PR → 人类审批 → merge commit → 下一 commit 写 ADOPTED）。
  **新增 gate 也算**：新增门会改变判定语义（可能替代、旁路或弱化旧门）。
- **`diagnostic`**：**不得**进入 `gates[]`，**不得**影响 `PASS/STABLE`、官方标定、参数采纳或任何控制流。
  一旦参与判定，即重新分类为 `gate`，补走完整循环。
- **防绕过检查**（`check-constants.mjs --params` 必须实现）：
  ① 既有 gate 的 `id/value/direction/limits` 与上一 lock 版本逐项相同、**不得删除**；
  ② 新增 gate 须由第二路审查其全部引用，确认无替代/旁路/弱化既有门。
- **官方标定门槛**：只认 ADOPTED 链中**哈希匹配**的已合入快照。
  新 gate 合入后、尚未被后续 ADOPTED 记录前 ⇒ 标 **「开发中」**，不得产出官方 `PASS/STABLE`。
- 无 `class` 字段 ⇒ `UNJUSTIFIED`，exit 1。
```

## 2. 当前 15 条的分类（两路合并）

| id | class | 依据 |
|---|---|---|
| `ALPHA` | gate | 族总 α |
| `CAL-MAXT-R.EPS_Q` | gate | 分位 MCSE 门 |
| `CAL-MAXT-R.EPS_P` | gate | p 值 MCSE 门 |
| `CAL-MAXT-R.DELTA_MC` | gate | codex 详版 δ_MC |
| `CAL-MAXT-R.R_MIN` | gate | 派生门 |
| `CAL-MAXT-R.R_MAX` | gate | 资源上限，决定可估性 |
| `CAL-MAXT-R.FWER_TOL` | diagnostic | v3 起不作主判据 |
| `CAL-MAXT-R.POWER_MIN` | diagnostic | 只报告 |
| `CAL-MI-M.H_TOL` | gate | 判据 |
| `CAL-MI-M.SE_TOL` | diagnostic | v4 已删除主判据地位 |
| `CAL-MI-M.COVER_MIN` | gate | 判据 |
| `CAL-MI-M.COVER_MARGIN` | gate | 判据（非劣界） |
| `CAL-MI-M.GAMMA` | **gate** | 改变 M* 判定（von Hippel 规则） |
| `CAL-MI-M.REF_M` | diagnostic | 精度/计算量 |
| `CAL-MI-M.MIN_REF_GAP` | diagnostic | 同上 |
| `CAL-MI-M.N_REP` | diagnostic | 计算量 |
| `CAL-FWER-α.FAM` | gate | 族结构 |
| `CAL-FWER-α.NSIM` | diagnostic | 模拟次数 |

（表里 18 行，因部分 id 在 `constants.json` 中状态为 DEPRECATED，实际非废弃 15 条。）

## 3. 结论：`CAL-MI-M.GAMMA` **必须 bump**

它是 gate（改变 M* 判定），所以：
- lock version 1→2（已做）
- 需要新 ADOPTED 指向 PR #8 的 merge commit `6d351c3`

**所以 PR #8 合入后，下一个 PR 必须写 `A-0005 → 6d351c3`，锁定的 lock 是 v2。**

## 4. 诚实边界

- 本合并稿**未送第三轮评审**。
- `class` 字段**尚未加进 `constants.json`**，`check-constants.mjs` 的防绕过检查（既有 gate 逐项不变）**尚未实现**。
- §2 的分类是两路合并初判；若后续发现某条分类错，需重新裁定并 bump。
