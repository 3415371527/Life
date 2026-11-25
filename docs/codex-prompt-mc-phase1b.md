你是对抗评审（第二路）。不放水。逐条结论，末行 VERDICT=PASS/FAIL。

背景：上一轮你审 Phase 1 给了 FAIL，四条承重。本轮逐条修，请复审。

修法对账：

① risk_aversion 不在协议 / has_food、curiosity 死字段（命题1）：
- `Observation` 加 `risk_aversion`（默认 1.0）、`thirst`、`cold` 字段，进 NDJSON 协议。
- `has_food` 生效：深度亏空/亏空且无食物 → `explore`（找食物），有食物 → `eat`。
- `curiosity` 生效：her.js `case 'explore'` 用 `radius = 8 + curiosity*24`（好奇越大走越远）。

② 静默 rest 兜底（命题2/3）：
- her.js 去掉 `const goal = (resp && resp.goal) || 'rest'`；`mindRequest` 返回 null 时**明确记录** `[AYANE] 心智服务不可达，保守休息` 并 return，不再静默。

③ 双情绪模型（命题3）：
- `Response` 加 `fear`（威胁/夜/低血）；her.js 的 `Needs.fear = resp.fear`，JS 不再另算恐惧。

④ thirst/cold/fear 未进协议（命题4）：
- `Observation` 加 thirst/cold，`Response` 加 fear，都进协议。

⑤ e2e 无佐证（命题4）：
- 新增 `minecraft/bot/test_mind.js`（NDJSON 客户端），e2e 结果落盘 `minecraft/bot/mind-e2e.log`。
- 实测落盘（5 组）：
  - 威胁→flee（arousal1 fear1）
  - 饿→eat（valence-0.7）
  - 饿+无食物→explore
  - 盈余+冒险(λ0)→explore（curiosity1）
  - 盈余+谨慎(λ3)→rest（curiosity0.25）

全仓 201 测试 0 失败（minecraft_mind 7 条）。

逐条裁决（PASS/FAIL）：
1. 四条承重是否都已从「代码强制 + 测试/落盘验证」落到位？
2. 上轮你留的「decide 是魔法数四分支查表，未靠心智」这条——本轮仍未改（仍用 mind 常量阈值做映射）。这条算承重还是可接受？若要真「靠心智」，是否必须换成 `Mind::act_by_free_energy`/`derive_goal`，还是「效价+风险厌恶→目标」这个映射本身就是心智？（给唯一判定）
3. 是否还有承重杀线未补，还是可以翻 PASS？

末行 VERDICT=PASS/FAIL。
