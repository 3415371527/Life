你是对抗评审（第二路）。不放水。这是 L3 子目标 2（形态素）预注册 v2 的**二审**（一审 FAIL：分相、架构、方程族、锁复制门控、杀线五条）。只审：①分相落实、②Schnakenberg 方程+Jacobian 四不等式写对没、③架构（MorphogenEnv+secrete）落实、④杀线落实。逐条 PASS/FAIL，末行 `VERDICT=PASS/FAIL`。

规格 `docs/PREREGISTRATION-L3-子目标2-形态素.md`（v2 已重写）。

# v2 改动（对一审五条）

1. **分相**：第一 gate 冻结动力学系数 const、不扩基因组（证「均匀初始+细胞分泌→斑图涌现」）；第二 gate 基因化（[u8;16] 迁移）后置单独审。
2. **架构**：`MorphogenEnv{a_local,i_local}` 局部版 + `secrete(state,genome,env)->(f64,f64)` 分泌回传；harness 持 A/I 数组，收分泌→反应→Laplacian 扩散→降解。
3. **方程族**：冻结 Schnakenberg，写下 Turing 失稳四不等式（f_u+g_v<0、f_u g_v−f_v g_u>0、d f_u+g_v>0、(d f_u+g_v)²>4d(...)），细胞分泌=对 a/b 的局部调制。
4. **图案→选择压**：锁单条「复制由局部 A 浓度门控」，砍「类型阈值化」和「两者」。
5. **杀线**：2D FFT 谱峰 k*≠0 + Moran's I 对 CSR 置换 + ≥N seed 可重复 + 两臂对照（D_A=D_I→无斑图；敲除门控→fitness 无差）。

# 请判（prereg §6 四问）

1. 分相（第一 gate 冻结 const、第二 gate 基因化）落实一审 ③ 了吗？「细胞分泌」在第一 gate 用 const 速率、状态依赖（活细胞分泌/空尸不分泌），是不是已经在偷跑「基因化」、还是纯粹物理？
2. Schnakenberg 方程 + Turing 失稳四不等式**写对了吗**？f_u/g_u/g_v 的偏导、u*v* 稳态，有没有符号或下标错？细胞分泌作为「对 a/b 的局部调制」是合法实现，还是该换方程族（Gierer-Meinhardt）或换分泌实现（分泌直接进 ∂u/∂t 源项而非调制 a）？
3. 架构（MorphogenEnv 局部版 + secrete 签名）落实一审 ① 了吗？还漏什么（A/I 场的守恒/数值稳定性、Laplacian 的 torus 边界、Empty 格是否承载场）？
4. 杀线（FFT k*≠0 + CSR + seed 可重复 + 两臂）落实一审 ⑤ 了吗？还有没有「待细化数字」残留（这是 FAIL 判据）？

VERDICT=
