① **PASS — founder confound 已消除**
- `src/bin/cellflesh_invasion.rs:75-89` 确为随机 resident 细胞改 `genome/lineage`、继承能量与位置；中性臂 genome 相同，是纯血统标记。
- 残差 2.1× 是噪声不是 confound：fix=2/293，1/N=0.003195，`SE_null=0.00330`，`z=1.10`；单侧二项 `P(X≥2)=0.241`；Wilson 95% CI `[0.0000, 0.0245]` 含 1/N。
- 落点非随机不构成 bias：按 resident 现存分布均匀采样，中性期望 P_fix≈1/N；μ=0 无双突变，无搭便车。保留项只是“1/N 基线应配 CI 报告”（归⑤）。

② **FAIL — s 仍不是“真 fitness”**
- 公式改对了（fitness∝1/T 下 s=T_r/T_i−1），但仍是**标称 s**，不是测量值。
- `src/cellflesh.rs:38-41` 代谢=0.05·max(T,1)、`src/cellflesh.rs:118-130` 复制门槛=max(T,1)×密度因子：realized per-capita 增长率未证明 ∝1/T；代码已无任何 r(T)/复制率校准（K-I4 被砍）。
- 结论：把“定义错”修成了“假设下的正确换算”，但 fitness=1/T 仍未被独立验证；0.667/4.0 当实测选择系数仍过度。

③ **FAIL — [1/4N,4/N] 又是拍脑袋**
- 该界不含 n_seeds、不来自抽样分布，与砍掉的 Moran [1/3,3] 同类。
- 客观判据应为：H0 p=1/N 的单侧二项检验（或报精确 95% CI 并要求 1/N 落入）。本数据 p=0.241，中性 PASS，但结论对不代表判据对。
- 上界 4/N=0.0128 只是凑巧接近 95% 单侧临界 4/293≈0.0137，非推导。

④ **FAIL（残留）— P_fix 是下界不是真值**
- mid：33/293=11.3% 未吸收，终值 ∈ `[0.8089, 0.9215]`。
- 中性同样截断：16 co → P_fix(0) ∈ `[0.0068, 0.0614]`，K-I1 的“≈1/N”被削弱。
- 应加吸收态判据：跑到 fix/ext 为止，co 当删失，报区间下界或删失估计。

⑤ **FAIL（残留）— 只写词没写数仍在**
- 无 N≈313 方差/CI（`measure_n` 只返均值，`src/bin/cellflesh_invasion.rs:112-144`）；无 P_fix 二项 CI；三臂 vs 中性无显著性检验（Fisher/双比例）。
- K-I2 的 `≥10×`、`≥0.2` 无统计依据（`src/bin/cellflesh_invasion.rs:173`）。
- 残留“Moran”字样：`src/bin/cellflesh_invasion.rs:111,146` 仍写“用于 Moran 预测”；`PREREGISTRATION-INVASION-FIXATION.md:29-35` 仍列 K-I4、且 K-I1 写 `≤0.05` 与实现 `[1/4N,4/N]` 不一致。
- 报告未更新：`docs/codex-report-invasion-fixation.md` 仍是旧数（neutral 3/179/111/7→0.0102、s=0.4/0.8）；`codex-report-invasion-fixation-v2.md` 为空。

VERDICT=FAIL