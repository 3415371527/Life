# 合并策略 · 两路合并稿

> 主路稿 `34-MERGE-STRATEGY-主路.md`（选 rebase）+ codex 独立稿 `/d/tmp/merge-strategy.out`（`MERGE-STRATEGY=merge`）→ 合并。
> **两路分歧**：主路 rebase，codex merge。按收敛循环，互读后整合。

## 0. 分歧与裁决

| 议题 | 主路（rebase） | codex（merge） | 裁决 |
|---|---|---|---|
| 主方式 | rebase：线性历史，边界无歧义 | **merge：保留 PR 原始 commit + 明确合并边界** | **codex** |
| 关键理由 | rebase 后 main 是直线 | merge commit **固定了经审批的完整代码树**，且**保留 PR 内原始 SHA** | **codex**（更强：审计时可直接引用 PR 里的 SHA，无需映射） |
| squash | 破坏审计 | 同 | **一致：关掉** |
| rebase 的问题 | 线性更好 | **重写 SHA，合并边界不如 merge commit 直观** | **codex**：若审计要追溯「PR 里某 commit → main 上哪个」，rebase 需映射表，merge 不需要 |
| **自引用问题**（主路漏） | 未提 | **`ADOPTED.json` 不能在自身所在 commit 内记录该 commit 的 SHA**（自引用不可能成立） | **codex（新增，关键）** |

## 1. 最终方案

```json
{
  "allow_merge_commit": true,
  "allow_squash_merge": false,
  "allow_rebase_merge": false
}
```

**只留 merge commit**：
- 关 squash：会压掉 pre/post 证据链
- 关 rebase：会重写 SHA，审计需映射表；既然 merge 已满足需求，不留第二种避免误选

## 2. 信任锚的完整链条（两路合并）

```
① agent 开 PR（推到 agent/* 分支）
② 人类审批（required_approving_review_count=1）
③ 人类用 **merge commit** 合入 main
④ **合入后**，从 main 读 merge commit SHA，写进 ADOPTED.json
⑤ ADOPTED.json 的写入必须是**后续一个新 commit**（不能自引用）
⑥ check-constants.mjs --params 校验：
   - ADOPTED.commit 是 HEAD 的祖先
   - 该 commit 的 constants.lock.json sha256 == ADOPTED.lock_sha256
```

**⑤ 是 codex 抓到的关键**：`ADOPTED.json` 若在 commit X 里记录 X 自己的 SHA，这是不可能成立的（写入时 X 还不存在）。必须：
- 要么由**下一个 commit** 记录上一个采纳的 SHA；
- 要么由**库外证据**（如人类签名文件）记录。

**主路方案**：`ADOPTED.json` 记录的是「**上一次**采纳的 merge commit SHA」，当前 commit 是「为这次采纳写记录」。这样永远不自引用。

## 3. 与 `2c` 的衔接

`2c` 已要求 `ADOPTED.json` 记 `commit` + `lock_sha256`，且 `commit` 必须是 HEAD 祖先。

**合并后补充**：
- `ADOPTED.json` 的每条记录 = 「上一个已合入 main 的 merge commit」；
- 写入它的 commit 本身**尚未**被采纳（它就是这次 PR）；
- 等这个 PR 被合入后，下一条记录才指向它。

**这形成一条链**：
```
merge_1 → ADOPTED[merge_1] (在 merge_2 里) → merge_2 → ADOPTED[merge_2] (在 merge_3 里) → ...
```
每条记录都指向**已存在且已合入**的 commit，无自引用。

## 4. 反例检查（两路合并）

| 情况 | 破坏？ | 处置 |
|---|---|---|
| 用 squash 合入 | **是**：pre/post 压成 1 个 commit | 仓库设置关掉 |
| 用 rebase 合入 | 不破坏锚，但审计需 SHA 映射 | 关掉，避免误选 |
| ADOPTED 自引用当前 commit | **是**：不可能成立 | 规则：只记上一个 merge commit |
| ADOPTED 记 PR head（未合入的 SHA） | **是**：该 SHA 不在 main 上 | `--params` 校验祖先关系 |
| ADOPTED 记录的 commit 的 lock 与 ADOPTED.lock_sha256 不符 | **是**：锚指向错误状态 | `--params` 逐值对账 |

## 5. 实施

1. 改仓库设置：`allow_squash_merge=false`、`allow_rebase_merge=false`（PAT 有 admin 权限）
2. 在 `2c` 里补一句：「`ADOPTED.json` 只记**上一个已合入 main 的 merge commit**，不得自引用」
3. 本次 PR #1 用 merge commit 合入（作为第一个锚点）

## 6. 诚实边界

- 本合并稿**未送第三轮评审**。
- 仓库设置**尚未修改**。
- `ADOPTED.json` 与 `--params` 的「只记上一个」逻辑**尚未实现**（只有条款）。
