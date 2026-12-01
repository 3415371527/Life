你是对抗评审（第二路）。只审 Stage 0f 预注册 v1.0 是否可开工；不放水。末行 `VERDICT=PASS/FAIL`。

背景：Stage 0e K0 VOID——无 baseline 同时过覆盖/对比度/漂移；1.5 覆盖 0.228、对比 11.59，但漂移 0.915（300 tick 内组织仍在长，测量窗混入生长瞬态）；2.0/3.0 漂移小但对比度塌（1.27/1.10）。Stage 0f **只加 warm-up，阈值原样不动**：

`docs/PREREGISTRATION-③-Stage0f-warmup稳态.md`
- episode = warm-up W + 测量 M=300；组织按 baseline+patch+cue 跑；forager 不参与 warm-up；测量起点 W 时 forager 重置、组织状态延续；所有指标只取 [W,W+M)。
- **W 定标（tissue-only，不用克隆/C2/K0）**：W 网格 {0,50,100,150,200,300}；稳态判据=相邻两个 50-tick 窗 alive 相对变化<5%（train 601–612）；每个 baseline 独立按 W 升序取第一个；全 baseline 无 W⇒作废。
- **K0 阈值原样**：测量窗覆盖≥0.20、对比度≥2.0、测量窗内漂移<0.15；baseline {0.5,1,1.5,2,3} 升序第一；test 501–512 泛化；不过⇒作废。
- 0f-I 仪器/0f-II 正式沿用 0e v1.2（C1 诊断、克隆基本+第二层+准确率+rollout、9 臂 max、Step1/Step2/K3、正式 Holm {K1,K2,K3}）；测量窗 = [W,W+M)；永不输出 B4；不调 0d/0e 阈值。
- K0a/K0b/K0c/K1/K2/K3/K4；诚实先验：1.5 可能 W=100–200 过；2.0/3.0 对比度塌救不了；warm-up 不保证克隆/C2 可学。

请只审：
1. warm-up 设计（W+M、测量窗 [W,W+M)、forager 重置、组织延续、patch/cue schedule 连续）是否唯一可执行？有无泄漏（warm-up 的 patch/cue 进入测量目标）？
2. W 定标（tissue-only、相邻两窗<5%、baseline 独立、W 升序第一）是否堵住“用 K0/克隆调 W”？5% 是否合理？
3. K0 阈值原样 + baseline 升序第一 + test 泛化是否够？测量窗漂移是否与 0e 的 0.15 同义？
4. 0f-I/0f-II 沿用 0e v1.2 是否有未携带的修正？矩阵/Holm/永不 B4 是否仍闭合？
5. 还有承重阻塞吗？若 PASS，第一条实现做什么；若 FAIL，只列承重阻塞。

逐条结论 + 承重杀线，末行 VERDICT。
