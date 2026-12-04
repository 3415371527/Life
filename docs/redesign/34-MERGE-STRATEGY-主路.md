# 合并策略 · 主路稿（merge / squash / rebase）

> 触发：人类问「创建并合并还是重基并合并」（= merge commit vs rebase）。
> 用途约束：`main` 的 commit 是 `ADOPTED.json` 的**信任锚**，必须可审计、不可被 agent 改写。

## 0. 结论（主路）

**选 `rebase`（重基并合并）**，且**只允许快进式重基**（fast-forward rebase，不产生 merge commit）。

理由见 §2；codex 独立稿另出，之后合并。

## 1. 三种方式的差异（针对本用途）

| 方式 | main 上产生 | PR 的 N 个 commit 变成 | 可追溯性 |
|---|---|---|---|
| `merge` | 1 个 **merge commit**（双亲） | 原 SHA 保留 | 好，但历史分叉，`git log --first-parent` 需额外过滤 |
| `squash` | 1 个**新 commit** | **压成 1 个**，原 SHA 消失 | **差**：PR 内的中间提交无法审计 |
| `rebase` | **无额外 commit** | N 个新 SHA，线性接在 main 后 | **最好**：线性历史，每个 commit 都可单独 `git show` |

## 2. 为什么选 rebase（针对「commit 作锚」）

### 2.1 线性历史让「锚」唯一
- merge 方式下，`ADOPTED.commit` 若指向 merge commit，它有两个父——「该次采纳包含哪些改动」需 `git log --first-parent` 才清楚。
- rebase 下，main 是一条直线，`ADOPTED.commit` 的前一个 commit 就是上一次采纳，**边界无歧义**。

### 2.2 squash 会破坏审计
- squash 把 PR 内所有 commit 压成一个新 SHA。
- 若 agent 在 PR 里做了「诊断 → 调参 → 对账 → 复审」四步，squash 后**只剩一个 commit**，`pre/post` 证据链在 git 层面消失。
- 这与 `2c` 的「调参前预注册、调参后复审」要求直接冲突。

### 2.3 rebase 的唯一代价
- PR 的 commit SHA 会被重写（新 SHA）。
- **但这对本用途无害**：`ADOPTED.json` 记录的是**合入 main 之后**的 SHA，不是 PR 分支的 SHA。
- 前提：**agent 必须等 PR 合入后，再从 main 读 SHA 写 ADOPTED**——不能预先写 PR 分支的 SHA。

## 3. 反例检查（哪些情况会破坏）

| 情况 | 是否破坏 | 处置 |
|---|---|---|
| PR 含多个逻辑独立 commit | rebase 保留全部 ⇒ **更好** | 无 |
| PR 分支落后 main 较多 | rebase 需解冲突，解冲突时 SHA 全变 | 无（合入后的 SHA 才是锚） |
| 有人用 squash 合入 | **破坏**：pre/post 证据链被压 | 仓库设置里**关掉 squash** |
| 有人用 merge 合入 | 不破坏，但历史分叉 | 可接受，但为一致性建议关掉 |
| agent 预先写 ADOPTED 指向 PR 分支 SHA | **破坏**：合入后 SHA 变，锚指向不存在的 commit | 规则要求：**ADOPTED 只能在合入后写**，且 `--params` 校验该 commit 是 main 祖先 |

## 4. 主路建议的仓库设置

```json
{
  "allow_merge_commit": false,
  "allow_squash_merge": false,
  "allow_rebase_merge": true
}
```

**理由**：只留一种方式 ⇒ 不会有人选错 ⇒ 规则不需要额外写「禁止 squash」。

## 5. 与 `2c` 的衔接

`2c` 已要求：
- `ADOPTED.json` 记 `commit` + `lock_sha256`；
- `--params` 与该 commit 的 `constants.lock.json` 逐值对账；
- `commit` 必须是当前 HEAD 的祖先。

**rebase 合入后**：`ADOPTED.commit` = main 上那个 rebase 后的 commit，它**一定**是 HEAD 的祖先（因为就在 main 上），校验自然通过。

## 6. 诚实边界

- 本稿是主路独立稿，**未与 codex 稿合并**。
- 仓库设置**尚未修改**（当前三种都开着）。
- 关掉 merge/squash 需要 `admin` 权限，当前 PAT 有。
