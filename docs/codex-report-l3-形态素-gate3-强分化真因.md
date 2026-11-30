**裁决**

先说总纲：候选 A/B/C/D 没有一个能对上现有证据，代码里有一个你没列出的第 5 因（**E：γ 参数失配**），并且它单独就能解释全部现象。逐条如下。

**1. 真因最可能是 E，不是 A/B/C/D**
- `form_pattern` 用 CLI `--gamma`（你的 γ=500）生成斑图：`src/bin/cellflesh_gate3.rs:157`、`src/bin/cellflesh_gate3.rs:30`。
- 共演化臂 `morpho = MORPHOGEN_DEFAULT` 后只改 `morpho.d`，`morpho.gamma` 从未赋值：`src/bin/cellflesh_gate3.rs:158-159`。`MORPHOGEN_DEFAULT` 的 γ=100：`crates/cellflesh-harness/src/lib.rs:473`。
- `advance_morphogen` 用的是 `morpho.gamma`：`crates/cellflesh-harness/src/lib.rs:502`。
- 结论：任何 `steps>0` 都在用 **γ=100 的动力学推进一个 γ=500 的斑图**，初场不在不动点上 → 斑图重组（幅值收缩 + 相位漂移），±0.3 窄窗专才掉出 `[u_opt±0.25]`，μ=0 追不回 → 全灭；通才中心窗反而扩大。
- 你的三条证伪都不触碰 γ：分泌只改 `a[i]`、`SECRETION_RATE=0` 仍是均匀 `a[i]`、预成场步数只改初场（advance 仍 γ=100）。所以它们与 E 完全相容，不能排除 E。
- 对 A/B/C/D 的落点：
  - B 第一半（`step_with_source` vs `step` 数值差）读代码即证伪：`crates/cellflesh-harness/src/lib.rs:851` 与 `:877` 对均匀源 `a[i]=0.1` 是逐位同式，无差异。
  - A 单独解释不了全灭：你 #3 的 `f(argmax)` 平移不变、看不到相位漂移；且 γ=500 场已静止，纯漂移是慢过程，难在 2000 tick 内打到 −0.656；E 是 O(Δγ) 强驱动，量级才对得上。
  - D 已被你自己的 #2+#3 组合削弱：`SECRETION_RATE=0` 意味着场变化是**自主的**（无细胞→场反馈），而 γ=500 场又已收敛静止 → 自主变化只可能来自参数失配，不是"真共演化脆弱"。
  - C 是次要变量，E 未排除前不必谈 C。

**2. 钉真因的杀线：你三条不够，缺最关键一条**
- 三条 (i)(ii)(iii) 全都打不到 E，按现在顺序做等于在测已知混杂物。
- **零代码实验（首选）**：跑 `--invasion --bilateral --gamma 100 --invasion-steps 100`（form 与 advance 都 γ=100，参数自洽）。若 Δf≈0 / 专才活 → E 实锤；若仍 −0.656，E 才被排除，A/B/D 才上场。
- **一行补丁（等价）**：`src/bin/cellflesh_gate3.rs:159` 加 `morpho.gamma = gamma;`，重跑 γ=500 `steps=100`。注意同一 bug 传染三臂：`src/bin/cellflesh_gate3.rs:157-159`、`:213-214`、`:251-252`。
- (i) 要用，但必须**同时记幅值 `range` 与质心/相位随 steps**：E 预测"幅值收缩 + 相移"，A 预测"纯相移、range 不变"——只记 m=1 相位区分不了 E 与 A。
- (ii) 在 γ 修复前做会被 γ 伪影污染（steps=1 也带错 γ）；修完 γ 后再做，且 B 的数值差半边已被读代码证伪。
- (iii) 随机播种检验 C，与 E 正交，不优先。

**3. 下一步次序**
- 方向对（先钉真因、再定"改方向"），但第一步错了：应先 grep/读代码查 `form_pattern` 与 `advance_morphogen` 的参数一致性，修 E 重跑，再做 (i)(ii)(iii)。把 (i)(ii)(iii) 放前面是在测一个已知混杂物。

**4. 漏掉的实验/隐藏手植**
- E（γ 失配）是最关键遗漏。
- 同一 bug 传染 `--freeze` 臂（`src/bin/cellflesh_gate3.rs:213-214`）与主共演化臂（`:251-252`），"freeze-field vs co-evolution" 对比也被污染，需一并修。
- 次要：`uopt_match_frac` 用 0.05 阈值（`crates/cellflesh-harness/src/lib.rs:798`），`specialist_frac` 用 0.1（`src/bin/cellflesh_gate3.rs:115`），度量不一致，不影响本结论但应统一。

VERDICT=FAIL