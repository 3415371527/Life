你是对抗评审（第二路）。只审 Stage 0d 正对照诊断 v1.3 是否修掉你 v1.2 FAIL 的唯一承重（Holm 门槛「11/12、10/12 同向」与官方幅值加权 signflip_p 两读）。不放水。末行 `VERDICT=PASS/FAIL`。

v1.3 已改 `docs/PREREGISTRATION-③-Stage0d-正对照诊断.md`：

1. **确认性统计量统一**：D1、D2-oracle 只用官方 `signflip_p` 幅值加权 exact sign-flip（2¹²，one-sided）；**删除「n=12 需 11/12、10/12 同向」等价句**；同向数仅描述性报告。Holm：family={D1,D2-oracle}，family-wise α=0.025；排序后较小 p<0.0125、另一 p<0.025（比较的是 signflip_p，不是同向计数）。
2. **NoAction 池均值显式 601–603**（D3 前置门）。
3. **D4 口径**：诊断在 **12×12 alive 窗**下以 evo seed 0xA002 重进化 C2Full S2，明确「非官方基因组」（官方 13×13 且未保存）。
4. v1.2 已过的 D2 主体（oracle 主轴、greedy 仅报告、第二层门、6 宫格）与 D3 映射/种子池/池化/初始 fitness 不变。

请只审：
1. 确认性统计量是否已唯一为官方 signflip_p？Holm 拆 0.0125/0.025 是否只比较 p、无同向计数等价？
2. NoAction 601–603、D4 非官方基因组是否钉死？
3. 还有承重阻塞吗？若 PASS，第一条诊断实现做什么；若 FAIL，只列承重阻塞。

逐条结论 + 承重杀线，末行 VERDICT。
