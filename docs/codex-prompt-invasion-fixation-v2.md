你是对抗评审（第二路）。不放水。这是受控入侵/固定实验 codex 四审复报（三审 VERDICT=FAIL 的三件 rigor 问题已修）。只审这三件改没改死 + 是否还有残留。逐条 PASS/FAIL，末行 `VERDICT=PASS/FAIL`。

# 三审三件 → 修法

1. **创始人 confound**（invader 500 能量 founder 入场，中性 3.2× 起始优势）→ 改为**随机 resident 细胞突变产生**（`src/bin/cellflesh_invasion.rs` 入侵相：随机选一个 lineage 0 的 resident 细胞，改 genome+lineage 为 invader，**继承能量与位置**）。中性 arm 现在是「纯血统标记漂变」。
2. **fitness s 定义错**（`s=(T_r−T_i)/T_r` 只是阈值比）→ 改 **Kimura `s=T_r/T_i−1`**（fitness∝1/threshold 下的正确选择系数）。
3. **Moran 定量伪定量**（空间 birth-death ≠ Moran）→ **砍掉 K-I4/Moran**，改 **K-I1 =「中性 P_fix≈1/N，∈[1/4N,4/N]」漂变基线核对**。

预注册偏差已全部披露（`PREREGISTRATION-INVASION-FIXATION.md` §6，含 n_seeds/T_comp/D/注入/invader 引入/K-I4 六处）。

# 最终结果（resident T=5.0，N≈313，300 种子，NoEstablish 7/300）

| 入侵者 | s(Kimura) | fix/ext/co/noest | P_fix |
|---|---|---|---|
| neutral T=5.0 | 0 | 2/275/16/7 | 0.0068（vs 1/N=0.0032） |
| mid T=3.0 | 0.667 | 237/23/33/7 | 0.8089 |
| fit T=1.0 | 4.0 | 291/2/0/7 | 0.9932 |

K-I1（0.0068 ∈[0.0008,0.0128]）、K-I2（0.9932 ≥10×0.0068，放大 146×）、K-I3（单调）全 PASS。

# 请判

1. ①「突变产生」的公平引入，是否真的消除了 founder confound？中性 P_fix 0.0068 vs 1/N=0.0032（差 2.1×）——这个残差是**纯抽样噪声**（fix=2/293，二项 SE≈0.0048，2.1× 在 1 SE 内）还是还有别的 confound（如 invader 落点在空间上的非随机性、遗传搭便车）？
2. ② Kimura s=T_r/T_i−1 现在是不是「真 fitness」？还是 fitness∝1/threshold 这个映射本身没被独立验证（代谢∝T、复制门∝T 都线性，但「fitness=1/T」是假设不是测量）？
3. ③ 砍 Moran 后，K-I1 的「∈[1/4N,4/N]」这个界是不是又拍脑袋？中性 P_fix 的漂变基线该用什么客观界？
4. ④ `mid` 臂 fix=237 但 co=33（11% 未吸收）——T_comp=15000 对 s=0.667 也截断了，P_fix=0.8089 是下界还是真值？要不要加「吸收态」判据（跑到 fix 或 ext 为止，coexist 不算）？
5. ⑤ 还有没有「只写词没写数」的残留？（尤其：N≈313 的方差/CI、P_fix 的二项 CI、三臂各自的统计显著性 vs 中性臂）

VERDICT=
