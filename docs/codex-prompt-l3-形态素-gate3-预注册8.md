你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

L3 形态素 gate3 预注册**第八轮**。前七轮 FAIL。v7 你 6 条：①match_frac 未实测 ②非平稳=2/3 seed 轶事 ③全程峰值=时间多重比较 ④K-G3-3 Δf 是 K-G3-1 几何动力学读数 ⑤K-G3-5 臂 b freeze-field 不漂预测为假 ⑥数字缺。

**v8 已把 pilot 跑完**（3 seed × 20000 tick，μ=0.01，release），实测：match_frac **峰值 0.788**（t≈4000）、**单调塌到 0.569**（seed 1/2 一致）；mean_uopt 分岔（seed1→−0.114、seed2→+0.089）；受控 μ=0 入侵 Δf=+0.12~+0.21。

# v8 关键改动

1. **砍 K-G3-3 入侵**（你 v6/v7 两次点名「几何冗余」）→ 降诊断；「专才更适」由 K-G3-1（几何）+ K-G3-2（分化涌现）承载。
2. **把 τ 漂移 + 历史依赖提主判**：pilot 已见（match_frac 单调塌 + mean_uopt 分岔），映射用户「Tier1 非平稳（τ 漂移 + 历史依赖）」。
3. **match_frac 时间平均 >0.55**（回避「自由取峰」的时间多重比较）。
4. **τ 漂移 = match_frac 斜率<0**（20 中 ≥16/20）；**历史依赖 = mean_uopt 跨 seed SD>0.08**。
5. **K-G3-5 臂 b 改「freeze-field 不降」**（standing variation 向冻结 argmax 收敛 → match_frac 持平/升），臂 a「freeze-μ 仍降」→ 合取才证 niche 自毁。
6. **非平稳诚实标「探索性动机」**（3 seed 轶事不冒充统计，20 seed 正式判死/活）。

# 完整 v8 杀线

- K-G3-1 几何前提：f(u_opt) 两侧峰 >f(0)+0.05；d=5 箱形拒掉。
- K-G3-2 分化涌现（主判）：match_frac 时间平均 >0.55，20 中 ≥17；对照 μ=0 无分群。
- K-G3-3 τ 漂移（主判）：match_frac 斜率<0，20 中 ≥16/20（p<0.01）且斜率均值 <−0.02/5000tick。
- K-G3-4 历史依赖（主判）：mean_uopt 跨 seed SD>0.08 且 ≥2 个符号群。
- K-G3-5 机制（二级）：臂 a freeze-μ 降 ∧ 臂 b freeze-field 不降；否则 FAIL。
- K-G3-3b 入侵 Δf>0、K-G3-4b Spearman 自相关（诊断）。
- K-G3-6 安全：K1 + K6≥0.8（pilot 回填 heredity）。

**设置**：场 Schnakenberg a=0.1 b=0.9 γ=100 d=10 dt=1e-6 dx=1/64 torus 64×64 预成图案后共演化 K=100 子步/tick；周转衰变 0.01+均匀注入 0.05(纯能量)+代谢 0.01+D=0.1+子代对称分裂 0.5；播种均匀同质 Type0 1/2+空 1/2 from_morphogen(0.15,0.01,0xE4,0,[0,0,0,0])；μ 主臂 0.01 对照 0、μ=0.001 诊断；T=20000 burn-in 5000 测量间隔 1000 N=20 seed {100..119} par_map；MUTABLE_MASK 只 byte8。

# 请逐条裁决（末行 VERDICT）

1. 砍 K-G3-3 入侵、τ 漂移+历史依赖提主判——是否符合「换法 1 净交付物」？
2. match_frac 时间平均 >0.55（回避时间多重比较）够硬吗？
3. τ 漂移=match_frac 斜率<0、历史依赖=mean_uopt SD>0.08 够吗？
4. K-G3-5 臂 b 改「不降」（向冻结 argmax 收敛）——闭合 v7「臂 b 不漂预测为假」吗？
5. 还有待细化数字/手植漏标/静默漂移吗？

VERDICT=
