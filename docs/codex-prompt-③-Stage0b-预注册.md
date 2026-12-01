你是对抗评审（第二路）。只审 Stage 0b 预注册 v1.0 是否可开工；不放水。末行 `VERDICT=PASS/FAIL`。

背景：Stage 0（连续移动高斯）pilot 18 点全灭，按预注册 VOID（任务不可判别）；Stage 0b 是**任务重设计=新预注册**（不调 Stage 0 网格）：把食物改成**离散短命斑块**，让「预测下一个斑块」有结构性价值。上级纲领 v4 PASS；Stage 0 v1.9 PASS 的骨架（2×2、S1/S2、C1/C2、train/test、exact sign-flip n=12、B12/B1/B5/B4、反炼狱、代谢接地）全部沿用；只换任务/观测/控制器维度。

`docs/PREREGISTRATION-③-Stage0b-短命斑块拦截.md` 要点：

- 世界：64×64 torus；episode 300；斑块 `T=50,150,250`、活跃 `[T,T+40)`、半径 4、不消耗；cue 窗口 `[T−20,T)` 每 tick `q_t=p_k+N(0,3²)`，cue 场 `exp(−d²/(2·3²))`；组织输入=patch_field+cue_field；边界全 wrap；时序同 Stage 0（组织用消耗前/当 tick 的 F_tissue）。
- Forager：动作 5、移动 1 格、E0=1、c_maint=0.0005、活跃斑块盘内 `gain=c_cap`、E≤0 结束；主指标净能量。
- 观测 59 维：全局粗 P1/P2 4×4×2=32；局部 3×3×2=18；E、局部 alive、上一动作 5、cue 2。
- C2：59→8 tanh、8→8 递归、8→5；576 权重+21 偏置=597 符号=149.25B，容器 160B；线性 295+5=300 符号=75B，同 160B 容器；2-bit 码/反射突变 0.05/符号。
- 进化：pop16、20 代、elite2、tournament3、3×300；所有臂同预算。
- 对照：贪心（当前活跃斑块，不用 cue）；cue-AR1（cue 窗内 20 tick 平均→q̂→走；窗口外停）；oracle（活跃→当前中心；否则 cue 窗→真实下一 p_k；否则停）；随机/无行动/同维线性/随机重连/统计场/shuffle/阈值关断/成本校准。
- pilot 9–13×3；18 点 c_move×c_cap；4 条件：随机池化中位∈[125,175]；oracle 15/15=300；gate(贪心,oracle,.20,.10)；gate(贪心,cue-AR1,.10,.05)；字典序第一；全灭⇒VOID。
- 正式 train 601–612/test 501–512；exact sign-flip n=12；ε=max(0.1|m|,0.05)；best-control train 选出 test 比；可行性门；计算上限；反炼狱；B5 新格 621–632/521–532。

请只审：
1. 短命斑块/斑块表/cue/组织输入/时序/初值是否逐字可执行？与 Stage 0 v1.9 的基板/边界/仪器是否兼容？
2. 59 维/597 符号/160B/线性 300 符号/突变核/对等预算算术是否成立？
3. 四个 pilot 条件在短命斑块任务上是否可能同时满足？会不会又结构性空集（例如 cue-AR1 太强使可学性门恒过，或 random 中位/ oracle 全 300 不相容）？
4. 贪心/cue-AR1/oracle 是否唯一、公平？cue-AR1 的 20-tick 平均与 oracle 的差距是否足以让 C2 有可赢空间，还是 C2 注定只是 cue 的延迟副本？
5. train/test、best-control、exact sign-flip、ε、可行性门是否承重？
6. 还有承重阻塞吗？若 PASS，第一条实现做什么；若 FAIL，只列承重阻塞。

逐条结论 + 承重杀线，末行 VERDICT。
