# 命题：把「效用决策模式 + 行动词汇表」从 her.js (Node) 下沉进 life crate (Rust)

## 背景（现状）

AYANE = life crate（Rust 脑，237+ 测试）× MC 身体（her.js / mineflayer）。治理原则已定：**Rust 唯一权威**。

现有两条决策路径：

1. **旧 `decide()`（已耦合）**：her.js 感知 → 发 `Observation` 给 mind_server(17322) → Rust `decide_oriented` 返回 `Response{goal: flee/eat/explore/rest, valence/arousal/...}` → her.js 按 goal 执行 MC 原语。决策在 Rust，执行在 Node，正确。

2. **新 `autoDecide()`（刚加，未耦合）**：我在 her.js 里用 JS 写了 `actionUtilities()`（9 个动作各算效用分）+ `autoDecide()` argmax，**完全绕过 Rust 脑**。这违反了「Rust 唯一权威」，把决策模式 + 行动词汇表留在了 Node 侧。

## 命题

把新 autoDecide 的「效用决策模式 + 行动词汇表」下沉进 Rust，使 Rust 脑成为**决策模式**和**行动词汇表**的唯一权威，her.js 退化为纯感知 + 纯执行。

## 设计（请审）

1. **行动词汇表进 Rust**：新增 `McAction` 枚举（放在 `minecraft_mind.rs` 或新模块）：
   `Fight, Flee, Eat, Drink, Collect, Chop, Farm, Shear, Milk, Rest, Explore`（11 个自动可决策动作）。
   任务动作（Craft/Place/Build/Mine/Fish/Torch/Breed/Fire）是手动/任务树触发，不进自动决策，不进枚举。

2. **环境机会 flag 进 Observation**（身体感知、脑决策——脑无 blockAt/entities，只能由身体喂）：
   `has_threat: bool`（复用已有 `threat_distance`）、`has_log: bool`、`has_drops: bool`、`has_farm: bool`。
   已有 health/food/thirst/cold/is_night/threat_distance 不变。

3. **效用决策模式进 Rust**：新 `utility_decide(obs) -> McAction`，效用分 argmax：
   fight=1.0(有威胁)；survival=max(hungry,thirsty,cold)*0.95；collect=0.5；resource=0.4(有原木&&白天)；farm=0.3；shear/milk=0.25；rest=0.35(夜)else0.05；explore=0.1(昼)/0.02(夜)。
   分式与我已在 her.js 验证过的一致。

4. **Response 携带具体动作**：`Response` 加 `action: McAction`（在 goal/情绪之外），her.js 的 autoDecide 直接执行它。

5. **her.js 重接**：`autoDecide()` 改为——感知（用 blockAt/entities 算 env flag）→ 发 Observation 给 mind_server → 收 `action` → 执行（保留 fight/chop/collect 等执行原语在 Node）。删除本地 `actionUtilities()` 的决策逻辑。

## 杀线（客观数字）

- K1：`utility_decide` 单测覆盖 argmax 排序（威胁→fight、饿→eat、夜→rest、昼有原木→chop 等）。
- K2：`cargo test` 全绿（含新增）。
- K3：her.js 决策路径不再本地算效用分（grep `score:` 在 her.js 消失）；决策只在 Rust。
- K4：her.js `node --check` 绿 + 实测 `get` 活动由 Rust 选出的 action 驱动。

## 请裁决

- 命题本身：是否「Rust 唯一权威」要求必须下沉？还是有更该做的？
- 设计 1–5 是否有漏洞/过度设计/更简做法？
- 效用 argmax 与现有 `decide_oriented`（FEP 目标派生 + 滞后 + 身份联想）是什么关系？是替换、并存、还是 argmax 应作为 FEP 的下游（FEP 定 goal → argmax 定具体动作）？

给 VERDICT=PASS/FAIL + 每条一句话理由。
