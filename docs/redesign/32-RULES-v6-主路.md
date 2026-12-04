# 规则 v6 · 主路稿（更严：逐漏洞给机器门）

> 人类令：「更严格，还有漏洞吗，还能更高标准更高上限的严格吗」。
> 输入：`AGENTS.md` v12 的 2c（v5，`RULES-REVIEW-V5=PASS`）。
> 本稿 = 主路独立设计稿；codex 独立稿另出（`/d/tmp/v6-design.txt` → `v6-design-codex.out`），之后合并。

## 0. 先纠正 v5 的一个**根本错误**

v5 写：「防 agent 自我放松，**不防有写权限的恶意攻击者**」。

**这是错的，而且是最危险的那种错**：

- 「agent 自我放松」**就是**「有写权限的 agent 在改文件」——两者是**同一个行为主体**。
- v5 用这句话把最该防的情形划到界外，等于给自己开了免检通道。
- 我当时写这句是为了「砍掉防篡改军备竞赛」（v4 的 TRIM 裁定），但**砍错了对象**：该砍的是「防外部攻击者」（确实无设施），**不该砍**「防自己」。

**v6 的威胁模型修正**：
```
防：本 agent（及任何在同一写域内的 agent）在任何时刻的自我放松。
不防：本机之外、写域之外的攻击者（无设施，如实承认）。
```
**关键**：既然 agent 有写权，就**不存在纯本地的信任锚**。所有「防自我放松」的门都只能做到：
- **可核查痕迹**（留下不可静默消除的证据）
- **降低静默成功的概率**（不是降到 0）
- **外部复核能发现**（人/另一路事后能查出）

**不许写「已防住」**——只能写「已留下什么痕迹」。

## 1. 14 个漏洞逐个判（能否用机器门关掉）

| # | 漏洞 | 能关？ | v6 处置 |
|---|---|---|---|
| 1 | G1 无机器门，诊断记录可事后补写 | **部分** | 诊断记录**必须在调参前的 git commit 里**；`--params` 检查该 commit 早于候选 commit。仍可伪造历史 ⇒ 留痕，不宣称关死 |
| 2 | 「取严」无偏序 | **能** | 在 `constants.json` 每行加 `direction: min\|max`，取严 = `min` 取更小 / `max` 取更大；无 direction ⇒ `UNJUSTIFIED` |
| 3 | 「取松须签字」无形式定义 | **能** | 放宽必须写 `waivers.json`：`{id, from, to, reason, approver, two_path: [主路证据, codex原文行号]}`，且 `--params` 校验 `to` 确实比 `from` 松（按 direction），否则 exit 1 |
| 4 | `status` 取值未枚举 | **能** | 枚举：`AGREED / AGREED-BY-HUMAN / CHOSEN-WITHIN-CONSTRAINT / PENDING-ARBITRATION / SUPERSEDED / DEPRECATED / UNJUSTIFIED`；其他值 ⇒ exit 1 |
| 5 | 协议自身无校验 | **部分** | 协议条款数/哈希写进 `requirements-v6.json`（已有）；新增「协议新增条款必须同时进 constants.json 或显式标 `NOT-A-NUMBER`」 |
| 6 | VERDICT 可伪造 | **不能** | 本机无签名设施。**留痕**：VERDICT 必须引用 codex 原始输出文件的**路径 + 该文件 sha256 + 该文件末行**；`--params` 校验该文件存在且哈希匹配。伪造者仍需真造一个文件 ⇒ 抬高成本，不宣称关死 |
| 7 | 「实测晚于候选」用 mtime 可伪造 | **能（换锚）** | 不用 mtime，用 **git commit 顺序**：`candidate_commit` 必须是 `measure_commit` 的祖先（`git merge-base --is-ancestor`） |
| 8 | ADOPTED.json 可指向任意 commit | **部分** | `--params` 校验：`ADOPTED.commit` 必须是当前 HEAD 的祖先；且该 commit 里 `constants.lock.json` 的 sha256 必须等于 `ADOPTED.lock_sha256` |
| 9 | lock 版本号无单调性 | **能** | lock 内 `version: <int>`，`--params` 断言 `new_version == old_version + 1`；跳号或回退 ⇒ exit 1 |
| 10 | 「不动门」清单硬编码，新增门不自动纳入 | **能** | 不动门集合 = `constants.lock.json` 里 `class: "gate"` 的所有条目（**数据驱动**，不硬编码）；新增 gate 类条目自动纳入 |
| 11 | 无回溯审计 | **能** | 新增 `cal/audit-history.mjs`：对 `cal/data/**` 每个产物重跑当时的 lock 版本，任一不合规 ⇒ 列 `HISTORICAL-VIOLATION`（不阻断，但必须列） |
| 12 | A→B→A 往返后中间实测有效性 | **能** | 候选哈希 = 状态内容哈希（非 commit）；`ADOPTED` 记 `candidate_hash`；同一 `candidate_hash` 的实测**可复用**（因为状态相同），不同 ⇒ 必须重测 |
| 13 | 多会话并发改 constants.json | **部分** | `--params` 前检查 `constants.json` 的 `git status` 必须 clean（未提交的改动 ⇒ exit 1）；并发仍可能互踩 ⇒ 留痕，不宣称关死 |
| 14 | **威胁模型划界错误** | **能** | §0 已改：防「本 agent 及同写域 agent 的自我放松」，不防「写域外攻击者」 |

**统计**：能关 9、部分 4、不能 1（#6，只能留痕）。

## 2. v6 增量条款（相对 v5）

```markdown
**2c 增补（v6，2026-12-04）**

**威胁模型（修正）**：防本 agent 及任何同写域 agent 的自我放松；不防写域外攻击者（无设施，如实承认）。
**不存在纯本地信任锚**：所有门只做「留痕 + 降低静默成功率 + 外部可复核」，**不许写「已防住」**。

**新增机器门（`check-constants.mjs --params` 必须全部实现，任一失败 exit 1）**
- **M1 偏序**：`constants.json` 每行必须有 `direction: min|max`；缺失 ⇒ `UNJUSTIFIED`。
- **M2 放宽须有据**：放宽值必须能在 `waivers.json` 找到条目，且该条目含两路证据（主路文件 + codex 原文行号）；否则 exit 1。
- **M3 状态枚举**：`status ∈ {AGREED, AGREED-BY-HUMAN, CHOSEN-WITHIN-CONSTRAINT, PENDING-ARBITRATION, SUPERSEDED, DEPRECATED, UNJUSTIFIED}`；越界 ⇒ exit 1。
- **M4 VERDICT 可溯**：`VERDICT` 必须带 `{path, sha256, last_line}`；文件不存在或哈希不符 ⇒ exit 1。
- **M5 时序用 git 而非 mtime**：`candidate_commit` 必须是 `measure_commit` 的祖先（`git merge-base --is-ancestor`）。
- **M6 ADOPTED 有效性**：`ADOPTED.commit` 是 HEAD 祖先；该 commit 的 `constants.lock.json` sha256 == `ADOPTED.lock_sha256`。
- **M7 lock 版本单调**：`version` 严格 +1；跳号/回退 ⇒ exit 1。
- **M8 门集合数据驱动**：不动门 = `constants.lock.json` 中 `class:"gate"` 的全部条目（不硬编码）。
- **M9 候选哈希去重**：候选状态用内容哈希（非 commit）；同哈希的实测可复用，异哈希必须重测。
- **M10 工作区 clean**：`--params` 前 `git status --porcelain constants.json constants.lock.json` 必须为空。

**诚实边界（必须随条款一起写）**
- M4 挡不住「伪造一份 VERDICT 文件」——只抬高成本，**不宣称关死**。
- M10 挡不住并发写；只挡「未提交就判」。
- G1 挡不住「伪造 git 历史」；只挡「未提交诊断就调参」。
- 本机无签名/外部托管 ⇒ **任何本地规则都不能提供密码学保证**。真正的独立复核只能由人（或另一台机器上的 agent）做。
```

## 3. 主路自评：还能更高吗

**能，但边际收益递减**：

| 再加什么 | 能挡什么 | 代价 |
|---|---|---|
| 每次 `--params` 都跑全量回溯审计 | #11 | 慢（O(产物数)） |
| `constants.json` 用 append-only 日志（非覆盖） | 静默改历史 | 文件膨胀、读取复杂 |
| 引入外部签名（若人类提供） | #6 真正关死 | 需要设施 |

**主路建议**：M1–M10 是**性价比最高的一档**——全部用已有设施（git + 文件哈希），无新依赖，覆盖 9 个能关的 + 4 个留痕。再往上就是「为严格而严格」，违反 2e「不许为流程收口刁难标准」。

## 4. 诚实边界

- 本稿是主路独立稿，**未与 codex 稿合并**。
- M1–M10 **全部未实现**——这是条款设计，不是已落地的门。
- 若 codex 认为某些门也不可关（比如 M4），按「两路冲突默认取严」处理，但**不得因此宣称已防住**。
