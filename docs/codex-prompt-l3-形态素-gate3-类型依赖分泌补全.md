你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

L3 形态素：γ 失配 bug 已修，类型依赖分泌（ACTIVE=0.1）已实测恢复专才增长（Δf=+0.14~+0.18，5/5）。现要审你前审点名的**三条补全**（overshoot 杀线 + 三臂 + Δf>0 判据），补齐才算收口。

# 已坐实（背景，勿重复审）

γ=500、μ=0、双侧 ±0.3 混播、共演化 steps=100、T=2000，Δf：
- 冻结场 +0.08~+0.20（几何更适基线）
- 对称分泌 ACTIVE=0 −0.09~+0.01（自毁中和）
- **类型依赖分泌 ACTIVE=0.1 +0.14~+0.18（恢复增长，5/5 全正）**

机制：`u_secretion = SECRETION_RATE + ACTIVE × u_opt[type]`（gap 专才 u_opt<0 少分泌/相对汇、spot 专才 u_opt>0 多分泌）。

# 三条补全方案（待你裁决）

**1. overshoot/runaway 杀线**
- 现象：spot 专才多分泌（0.02+0.1×0.3=0.05）可能把 spot 的 u_local 推到 >+0.55，出它自己窗 [0.05,0.55] → 另一种自毁。
- 杀线：ACTIVE 扫 {0.04,0.08,0.12,0.2,0.3}，每层测 (a) 场 u_local range 有界（无 NaN、u≥0、不炸）；(b) 专才增长 Δf 与 ACTIVE 的关系——**期望先升后降（中间 ACTIVE 最优，过大过冲害 spot）**，报告峰值 ACTIVE 与过冲塌缩点，不 cherry-pick。

**2. 三臂（拆一因多效）**
- μ=0 入侵下 u_opt 固定，可手动设分泌符号，三臂：
  - aligned：`u_sec = 0.02 + ACTIVE×u_opt`（gap 少、spot 多）
  - anti-aligned：`u_sec = 0.02 − ACTIVE×u_opt`（gap 多、spot 少，反号）
  - zero：`u_sec = 0.02`（对称）
- 杀线：aligned 恢复增长（Δf>0）、anti-aligned **不恢复**（Δf≤0 或显著劣于 aligned）、zero 中性（Δf≈0）→ 坐实「符号对齐」是保护因（不是任意类型依赖）。

**3. Δf>0 判据（替换空转的 >Δf_passive）**
- 主判：aligned 臂 Δf **> 0**（专才增长），20 seed 单侧符号检验 ≥16/20（p<0.01）；且与 zero 臂（应 ≈0）做 **Fisher 精确检验**（aligned 专才存活 vs zero 专才存活）p<0.01。
- 次级：anti-aligned 臂 Δf **≤ 0** 或显著 < aligned（paired），坐实方向性。
- f_spec 分母 = 专才活格/总活格（|u_opt|>0.15 为专才），活群 guard：总活格 ≥ 0.5×初始。

# 请逐条裁决（末行 VERDICT）

1. **三条补全是否闭环**：overshoot 杀线 + 三臂 + Δf>0 判据，是否把「类型依赖分泌=保护者」的 claim 钉到可复现？
2. **三臂的 anti-aligned 臂**：`u_sec = 0.02 − ACTIVE×u_opt` 会不会因为「gap 多分泌把 gap 抬浅、spot 少分泌把 spot 压低」而**反向帮助**（正好把两个 niche 都推向对方）？还是它必然更坏？
3. **overshoot 的「先升后降」期望**：ACTIVE 过冲害 spot 的机制对不对？还是 spot 专才多分泌只会让 spot 更极端、不会出窗（因为相对门控减均值）？
4. **Δf>0 判据的统计**：单侧符号检验 + Fisher 精确，够不够？还是该用连续 Δf 的 paired/置换？
5. 还有「待细化数字」「隐藏手植」吗？

VERDICT=
