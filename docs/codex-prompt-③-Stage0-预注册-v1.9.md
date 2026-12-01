你是对抗评审（第二路）。只审 Stage 0 预注册 v1.9 是否修掉你 v1.8 FAIL 的两条承重（B §4 cue-AR1 评估域；C F 场 d 跨接缝度量）。不放水。末行 `VERDICT=PASS/FAIL`。

v1.9 已改 `docs/PREREGISTRATION-③-Stage0-预测行动代谢.md`：

## B §4
- 删除「cue-AR1 仅在 train 上评估」；改为：**C1 在 train 上拟合；cue-AR1 无参数（固定 20-tick 滑动平均，无需拟合），在 train（best-control 选择）、test（Step 1）与 pilot（校准）上均评估；同维线性/C2 在 train 上进化；C2 test 冻结。**

## C F 场 d
- 新增：**d=环面最短距离**（dx=min(|x−cx|,64−|x−cx|)，dy 同，d=√(dx²+dy²)）；与全局 wrap 一致。
- 换向 4 向显式 `{(1.2,0),(−1.2,0),(0,1.2),(0,−1.2)}`（允许等于当前向）。

请只审：
1. §4 的 cue-AR1 评估域是否已与 best-control/test/pilot 全部一致？还有残留「仅 train」吗？
2. d=环面最短距离是否唯一、与全局 wrap 一致？近缝行为是否随读法唯一？
3. 4 向显式是否无歧义？
4. 还有承重阻塞吗？若 PASS，第一条实现做什么；若 FAIL，只列承重阻塞。

逐条结论 + 承重杀线，末行 VERDICT。
