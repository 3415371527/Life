你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

L3 形态素 gate3 预注册**第五轮**。前四轮 FAIL。v4 你的 5 条：①空间分离量度 Δu_emergent 是条件均值差、可被单 cline 骗过，需 Moran's I/重叠指数/邻居符号翻转率 ②d=5 平场对照连搅拌一起关掉，需 niche 在场+关搅拌一臂 ③freeze-field「停推进形态素」会弛豫到平场自相矛盾，需显式 clamp ④5% 门槛与 20/20 太脆 ⑤f_spec 无阈值、置换 p 合并未写、byte8 突变核零偏未预注册、K6 依据未给。v5 逐条闭合，请裁决。

# v5 修正

1. **空间分离改 Moran's I**：二值场 s[i]=1 if u_opt[i]>0（正偏好格）的 Moran's I（rook），空间重排 R=10000 超 99 分位。直接测「正偏好格空间聚集」，非条件均值差；场已知是斑点（gate1）→ 聚集=正/负偏好分成两个空间亚群。弃 Δu_emergent。
2. **双对照各关一轴**：(c1) d=5 平场+门控 ON+同 μ（关 niche，测 r 与 u_opt 无关）；(c2) d=10 场+门控 OFF+同 μ（关选择，测 Moran's I 分离消失）。门控 OFF 改复制动力学=机制消融本身非混淆。
3. **freeze-field = 显式 clamp u,v 到快照值**（不跑 PDE、不弛豫到平场）；臂 a freeze-μ 在 burn-in 后 standing variation 快照上介入；臂 c 用 r 对总密度 N(t) 线性回归取残差判漂。
4. **阈值/通过率**：f_spec>0.6；20 seed 中 ≥17 通过（0.85 通过率报 CI）；置换 p 跨 20 seed Fisher 合并；箱最低占用 ≥10；byte8 突变核 `^=1<<bit` 对称零偏预注册；μ=0 对照预注册 u_opt 塌缩单峰（中性性检查）。
5. **校准阶段**：pilot 回填数值常数（场 SD/箱占用/K6 基线/快照 standing variation），机制/臂/统计量冻结、只回填常数。

# 完整 v5 杀线

- K-G3-1 几何前提：f(u_opt) 两侧各峰 >f(0)+0.05；d=5 箱形拒掉。
- K-G3-2 分化涌现（主判）：(a) 负/正组各≥5% 且 f_spec>0.6；(b) u_opt 符号 Moran's I 空间重排 p<0.01；20 中 ≥17 满足；对照 μ=0 单峰无分离。
- K-G3-3 专才更适（主判）：r(u_opt) 专才箱>通才箱（每 seed 置换 p<0.01 + Fisher 合并）；对照 c1 d=5 平场 r 平、c2 门控 OFF 无分离。
- K-G3-5 非平稳直测（二级）：臂 a freeze-μ 漂 ∧ 臂 b freeze-field 不漂（扣臂 c 密度残差）；否则 FAIL。
- K-G3-3b/K-G3-4 诊断：τ 漂移 Spearman、历史依赖主导 byte8 聚类，null=μ>0+d=5。
- K-G3-6 安全：K1 每 tick + K6≥0.8（pilot 回填基线）。

**设置**：场 Schnakenberg a=0.1 b=0.9 γ=100 d=10 dt=1e-6 dx=1/64 torus 64×64 预成图案后共演化 K=100 子步/tick；周转衰变 0.01+均匀注入 0.05(纯能量)+代谢 0.01+D=0.1+子代对称分裂 0.5；播种均匀同质 Type0 1/2+空 1/2 from_morphogen(0.15,0.01,0xE4,0,[0,0,0,0])（0xE4=byte6 分化表、u_opt=0→byte8=0x80）；μ 主臂 0.01 扫 {0.001,0.01} 对照 0；T=20000 burn-in 5000 W=500 N=20 par_map；MUTABLE_MASK 只 byte8。

# 请逐条裁决（末行 VERDICT）

1. Moran's I（u_opt 符号二值场）+ 空间重排，是否补上 v4「cline 骗过 Δu_emergent」漏洞？
2. 双对照 c1(d=5 关 niche)/c2(门控 OFF 关选择)，能否把「niche matching 选择」与「突变搅拌」拆成独立机制？门控 OFF 改复制动力学仍是混淆吗？
3. freeze-field=显式 clamp u,v（不跑 PDE）是否闭合 v4「弛豫到平场」矛盾？臂 a 介入快照定义够吗？
4. 「≥17/20 + Fisher 合并」是否比 20/20 稳？
5. 校准阶段（pilot 回填常数、机制/臂/统计量冻结）符合「杀线冻结」纪律吗？
6. 还有待细化数字/手植漏标/静默漂移吗？

VERDICT=
