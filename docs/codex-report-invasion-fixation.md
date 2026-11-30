**复现核对**
- 重跑 `target\release\cellflesh_invasion.exe`（694.7s），数字全部复现：N≈313；neutral `fix=3/ext=179/co=111/noest=7` → P_fix=3/293=0.0102；mid `267/17/9/7` → 0.9113；fit `293/0/0/7` → 1.0000。
- 报告把中性 `P_fix/Moran` 写成 “—”。实际是 **0.0102/0.0032 = 3.19**，这是被省略的关键数字。

**逐条判定**

**① 机制链 — PASS（核心修对），但“最小机制/每次都是真错误”FAIL**
- 5 步诊断实质成立：threshold 只设复制门/承载量而非增长率（对）；keep=0 付不起代谢（对）；代谢 5.0/tick 远大于可负担流入（方向对）；4 角注入造梯度→近源 coexist（对）；均匀注入下 keep=0 无法建群（Allee，对）。最终引擎（均匀注入 + 代谢∝T + keep>0 + 种子桥接）是合理的竞争性取代最小集合。
- 但“最小”未证明：`0.05 / 0.5 / 500` 是调出来的常数，不是推导值；`src/cellflesh.rs:22` 的 `METABOLIC_SCALE=0.05` 无独立性证据。
- 步骤 3 的 “~2.5/tick” 无推导，属未验数字；步骤 5 的 “种子能量 500” 过调——建立只需首 tick 后能量 ≥ need=5，即种子 ≥ ~10.5，50 就够（findings 文档自己写 50，代码/复报写 500，内部不一致）。
- 漏了一个设计 confound：invader 以 **500 能量 founder** 入场（`src/bin/cellflesh_invasion.rs` 对 `SEED_ENERGY=500`），中性也有 3.2× 的起始优势。

**② fitness=输入 — FAIL（“真 fitness”意义上）**
- “输入变量”成立：μ=0、T_i 预先设定、lineage 区分、非事后算——这比一审的 `s_mutant` 事后算是实质修复，可给 PASS。
- 但 `s=(T_r−T_i)/T_r` 只是阈值比的重新标注：它不是复制率，也不是 Kimura 的选择系数。若按 prereg 自述 `fitness∝1/threshold`，Kimura 的 s 应为 `T_r/T_i−1`（mid=0.667、fit=4.0），不是报告用的 0.4/0.8。
- 它作为相对 R* 代理，只在 “R* 线性于 T 且 T≥1” 下成立（代谢 `0.05·T`、复制门 `T·density` 均线性），这条假设报告从未陈述或验证。
- prereg K-I4 明确要求“校准各类型单独复制率 r，s=(r_i−r_r)/r_r”，实现被静默替换成阈值比。

**③ K-I1..K-I4 — FAIL**（K-I1 FAIL / K-I2 PASS / K-I3 PASS / K-I4 FAIL）
- **K-I1 FAIL**：0.0102 不是 ≈1/N（1/N=0.0032，1/(N+1)=0.00318，差 3.2×）。且中性 111/300=37% 仍是 coexist → `T_comp=15000` 对中性未到吸收态，0.0102 是**截断值**不是终极 P_fix。`≤0.05` 太松（=15.6×1/N），根本测不到“中性≈1/N”。
- **K-I2 PASS**：放大 98× 是真实的；但 `≥10× / ≥0.2` 无统计依据，应换成二项 CI 或对 P_fix(0) 的比值检验。
- **K-I3 PASS**：0.0102 ≤ 0.9113 ≤ 1.0 单调成立；三点单调是弱检验，但作为 sanity check 立得住。
- **K-I4 FAIL**：只校 mid/fit、漏中性（3.19 会 fail 该带）；fit 的 1.25 基本是上限 `1/Moran=1.253`（P_fix 封顶 1.0 自动逼近 1）；`[1/3,3]` 是拍脑袋。定量一致性没有被真正检验。

**④ Moran 定量 — FAIL（不 meaningful）**
- Moran 前提（固定 N、完全混合、s=per-capita 增长率差）这里全不满足：N 波动、局部 birth-into-empty、s 是阈值比、invader 是 500 能量 founder。
- 偏差 1.25–1.65× 归“空间粘滞”没有任何测量（无 well-mixed 对照、无粘滞量化）；且中性偏差更大（3.19×），说明不是单一粘滞效应。
- 正确结论是：空间 birth-death 的 P_fix 本来就不等于 Moran 公式，K-I4 是伪定量。

**⑤ NoEstablish — PASS**
- 排除正当：NoEstablish 发生在 sat 相、入侵之前，与 invader 类型无关，三臂同为 7/300，条件在“resident 已饱和”上是干净的。
- 但 7/300=2.3% 的 resident 基线灭绝应作为**独立可行性指标**报告并查根因（500 能量+稳定注入为何仍有 2.3% 崩溃），不能只当“无效实验”丢掉。

**⑥ 词 vs 数 — FAIL**
- 残留：中性“≈1/N”与实际 3.2× 矛盾；“空间粘滞”无数字；“2.5/tick”无推导；prereg 偏差未披露（`n_seeds` 500→300、`T_comp` 20000→15000、D 1.0→0.5、注入改均匀、K-I4 的 r 校准被换）；invader 位置 prereg“随机空格”→代码固定 `(2,2)`。
- 文档内部不一致：findings 写“种子能量 50”，代码/复报写 500。

VERDICT=FAIL