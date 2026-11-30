你是对抗评审（第二路）。不放水。这是 L2 多细胞发育的**预注册审**（非实现审）。只审：①三个设计分歧的裁决对不对、②C4 杀线是否可操作、③有没有「只写词没写数」。逐条 PASS/FAIL，末行 `VERDICT=PASS/FAIL`。

背景：L1（基因+代谢+复制，K1/K5/K6）已收口，发育 deferred 到 L2。规格 `docs/PREREGISTRATION-L2-MULTICELLULAR.md`。已有地基：`lsystem.rs`/`cellular_automaton.rs`/`reaction_diffusion.rs`/`morphology/`。

# 三个设计分歧

**A. CellState 扩展**（K0b 钉死 `{Empty, Structure}`）：
- A1 `{Empty, S(u8)}`（Structure 带类型字节）vs A2 `{Empty, Type0..3}`（固定 4 类型）。
- 问：K0b 修订算「源头重审」还是 L2 独立扩展？

**B. 身体蓝图编码**（[u8;8] 怎么装）：
- B1 L-system（生长规则）vs B2 发育程序（replicate 按邻居查表）vs B3 纯类型标签。

**C. 发育机制**（develop 签名 `(&Genome,&mut CellState)` 无邻居）：
- C1 分化放 replicate（有 Neighborhood）vs C2 改 develop 签名加邻居 vs C3 发育阶段计数（无空间分化）。

# 请判

1. A：该 A1 还是 A2？CellState 扩展是否触发 K0b 重审（还是 K0b 只约束「substrate 看不到 Grid/Ledger」、类型数随便扩）？
2. B：B1/B2/B3 哪个最简且够 C4？还是「最小身体」根本不需要 L-system，只需要「1 个基因位点决定 1 个类型」就够？
3. C：无邻居的 develop 怎么做出**空间分化**？C1（分化放 replicate、按 4 邻居决定子代类型）是不是唯一能做出空间身体的？C3 的「阶段计数」是不是伪分化（非空间）？
4. C4 的①②检验（敲除消失 + 基因型相关非位置）是否可操作？置换检验 p<0.05 的样本量/统计怎么定？
5. 还有没有「只写词没写数」的残留？

VERDICT=
