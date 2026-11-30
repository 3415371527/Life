你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

这是 L3 形态素 gate3 预注册的**第二轮审**。上一轮你判 FAIL（6 条全成立）：①门控使能位 byte4 bit1 会被 μ 关掉成作弊通道（致命）②niche 自毁→非平稳在相对门控下是伪涌现（均匀分泌被减场均抵消）③K-G3-1 测量自相矛盾 ④kendall_tau tie 固定分母致 μ=0 对照 τ=0 ⑤128bit Hamming 混入死基因 u_opt[1..3] ⑥μ=0.01 突变噪声平凡满足漂移指标。本轮 v2 逐条修，请裁决是否 PASS。

# v2 修正摘要（对应你的 6 条）

1. **门控位冻结**：新增 `Params::MUTABLE_MASK: [u8;16]`（默认 `[0xFF;16]`=现状）。gate3 主臂只 `byte8`（u_opt[0]）可变，其余 15 字节冻结——含 byte4 bit1（门控 ON 恒开）、threshold/metabolic/diff/seed/u_opt[1..3]（死基因）。
2. **niche 自毁降为假设**：不再当无条件涌现。换法 1（niche matching）只认领「让专才更适」（K-G3-1 几何测度），「非平稳」用 K-G3-5 突变冻结窗直测，预注册它大概率 FAIL。
3. **K-G3-1 改几何测度**：f(u_opt)=可复制面积占比（冻结图案，无细胞动力学），argmax 在 u_opt<−0.1（符号感知，负侧宽平台）。
4. **K-G3-3 弃 kendall_tau 换 Spearman** + 「两窗都 ≥2 非零箱」门槛 + 置换锚定；对照改门控 OFF（无选择压）而非 μ=0 单箱。
5. **K-G3-4 只统计 byte8 Hamming**（8 bit），不统计死基因。
6. **K-G3-2 改定向漂移**（u_opt 均值朝 K-G3-1 argmax 靠，跨 seed 符号检验），不再用「≥2 箱+均值位移 0.02」空洞阈值。

# 完整 v2 设计（请核对）

**手植**：A 门控 |u_local−u_opt|≤0.25（gate2 已有）；B 对称分泌 (0.02,0)（gate2 已有）；C μ>0 只漂 byte8（u_opt[0]）+ MUTABLE_MASK 冻结其余（本 gate 新增，标为诚实隔离）。

**设置**：场 Schnakenberg a=0.1 b=0.9 γ=100 d=10 dt=1e-6 dx=1/64 torus 64×64，预成图案（2e6 步）后共演化（K=100 子步/tick）。周转：衰变 0.01+均匀注入 0.05+代谢 0.01+D=0.1+子代对称分裂 0.5。播种均匀同质 Type0 1/2+空 1/2，单基因组 from_morphogen(0.15,0.01,0xE4,0,[0,0,0,0])（通才 u_opt=0）。μ 主臂 0.01（只 8 bit→每代 0.08 bit），扫 {0.001,0.01,0.1}，对照 μ=0。T=20000、burn-in 5000、W=500、N=20 seed par_map。

**杀线**：
- K-G3-1 专才更适：冻结图案上 f(u_opt)=可复制面积占比，argmax<−0.1 且 f(argmax)>f(0)+0.05；对照 d=5 平坦。
- K-G3-2 偏好可漂：20 seed u_opt 均值朝负 argmax 靠，单侧符号检验 p<0.01 且位移>0.05；对照 μ=0 恒 0。
- K-G3-3 τ 漂移：滑窗 W=500 净增长 + 相邻窗 Spearman ρ，burn-in 后有效窗对 ≥50% ρ<0.6；对照门控 OFF ρ≥0.8。
- K-G3-4 历史依赖：20 主导 byte8 两两 Hamming ≥4；对照 μ=0 ≤1，同历史 ≤1，置换 p<0.01。
- K-G3-5 机制直测：T1 建立专才→冻结 μ 跑 T2→f(u_opt) 冻结窗内仍漂？是=机制真；停=非平稳 FAIL（如实报）。
- K-G3-6 安全：K1 每 tick + K6 遗传性 ≥0.8。

**诚实边界**：主判死/活看 K-G3-1（净交付物）；K-G3-5 大概率 FAIL（换法 1 天花板=专才更适，非平稳需换法 2/3）；MUTABLE_MASK 是「隔离单变量」的实验控制、标手植；「更适」=几何可复制面积（fitness 上界）；历史依赖达标禁标开放式。

# 源码上下文（核对用，Windows D:\game\game\Life）

- `mutate()`（`crates/cellflesh-harness/src/lib.rs`）现翻全部 128 bit，v2 要加 `P::MUTABLE_MASK` 过滤。
- `replicate()`（`crates/cellflesh-substrate/src/lib.rs`）门控读 `genome.u_opt(parent.type_index())`；门控 OFF（bit1=0）跳过检查处处可复制。
- `tick_world_coupled` 先 advance_morphogen K 步算 u_mean，`env.u_local = field.u[i]−u_mean`。
- `kendall_tau`（lib.rs:570）tie 忽略版分母固定 n(n-1)/2。
- `phenotype_key`（types lib.rs:155）17bit 含 u_opt 2bit，**不含 byte4 bit1**（你 v1 点名的盲区）。
- `Genome [u8;16]`，byte8=u_opt[0]（[−0.5,+0.5] 8bit 编码）。

# 请逐条裁决（末行 VERDICT）

1. MUTABLE_MASK 只 byte8 可变——干净解决「门控位作弊+死基因/成本轴混淆」吗？还是门控使能该改成 Params 级开关更诚实？
2. K-G3-1 几何测度 f(u_opt)=可复制面积占比——是否等价「专才更适」，还是只是「图案形状重述」（能量/密度/占据历史会不会推翻几何推论）？
3. K-G3-3 弃 kendall 换 Spearman + ≥2 非零箱 + 置换锚定——τ 漂移是否本质不可与「突变搅拌」区分、必须靠 K-G3-5 冻结窗才算数？
4. K-G3-5 冻结窗直测设计对不对？会不会测的是「细胞重分布」而非「fitness 景观漂移」？T1/T2/阈值怎么钉？
5. K-G3-4 byte8 Hamming ≥4 会不会太松（随机两 byte8 期望 Hamming 4）？该 ≥5 还是别的散度？
6. 还有「待细化数字」「手植漏标/静默漂移」吗？

VERDICT=
