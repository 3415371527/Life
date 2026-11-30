核对源码后逐条裁决。关键事实先钉死：分泌公式现为 `secretion_rate() + active_coupling() * genome.u_opt(...)`（`crates/cellflesh-substrate/src/lib.rs:73`、`75`），突变里对称游走只特判 `idx==8`（`crates/cellflesh-harness/src/lib.rs:140`），门控 `|u_local−u_opt|≤0.25`（`crates/cellflesh-substrate/src/lib.rs:84`、`105`）。

**1. 设计对不对**
- 拆分本身干净：`byte12=s_gene` 作乘法因子，把「分泌方向」从「偏好大小」拆开，`SECRETION_RATE + ACTIVE×s_gene×u_opt` 正确复现 aligned/anti/zero 三态。
- 连续 `[−1,+1]` 优于 binary 符号位：binary 删掉了 `s_gene=0` 的中性态、且无渐变趋近，会把可达性墙进一步抬高；连续编码保住中性 0 与可漂移的渐变，选得对。
- **但主判与设计定义自相矛盾，致命**：设计定义「对齐 ⟺ `s_gene>0`」（s_gene=+1 → gap 少分泌、spot 多分泌），而杀线写的是 `mean(s_gene×sign(u_opt))>0`，后者测的是「s_gene 与 u_opt 同号」。
- 代数展开：对 spot 尾（u_opt>0）贡献 = `+s_gene`，对 gap 尾（u_opt<0）贡献 = `−s_gene`。全对齐态（`s_gene≡+1`、双尾对称）下该统计 ≈ `mass_pos − mass_neg ≈ 0`；而「spot 对齐 + gap 反号」的混合破坏态（spot `s_gene=+1`、gap `s_gene=−1`）却给 **+1**。即主判会拒绝真正的对齐态、奖励半破坏态。这条判据数学上写反了。
- 实现隐患：`mutate` 只特判 `idx==8`，byte12 若不真加进对称游走分支就回落到 bit-flip 不对称核（正是 byte8 已修的那个 bug）。设计里写「同款对称游走」必须落到代码，否则 s_gene 自带符号偏置。
- **本条 FAIL**（拆分/编码 PASS，判据 FAIL）。

**2. 「可达性墙」预判对不对**
- 预判对，且有实测背书：同质通才 μ>0 只收敛到弱分化（u_opt≈±0.03~0.09，非 ±0.3，见 `docs/cellflesh-gate3-findings.md`）；已坐实 zero 臂强专才 median Δf=−0.506（自毁）、anti 全灭、aligned 才 +0.186。
- 机制对：u_opt≈0 时 `s_gene×u_opt≈0` → s_gene 严格中性；弱分化下对称 vs 对齐分泌之差 `ACTIVE×2×s_gene×u_opt` 远小于 `U_WIDTH=0.25`，没有方向。所谓「对称分泌的微弱自毁」在弱分化不存在（弱专才窗≈通才窗，不自毁）。是零梯度 + 阈值的硬墙，不是可爬的弱梯度。
- 但这是**待验证假设**：按现设计若 FAIL，也分不清是「墙」还是「T=20000 漂移量不够」。必须补消歧臂（见 5）。
- **本条 PASS**（预判成立，但实验缺消歧设计）。

**3. 杀线够不够**
- 不够，主判数学反了（同第 1 条）。正确判据是：强分化子群（两尾 mass 各 ≥0.15）的 **`mean(s_gene)>0`** 且显著，最好分尾都测——`mean(s_gene | u_opt>+0.15)>0` 与 `mean(s_gene | u_opt<−0.15)>0` 同时成立。
- 「sign 一致性率」同样错：gap 尾的一致（`s_gene<0`）正是反号，会奖励破坏态。
- 主判与次级判据条件化纠缠：主判条件化在 `|u_opt|>0.15` 子群上，而墙成立时该子群≈空 → 主判在几近空集上空转/纯噪声。必须写 joint 逻辑：次级（双峰）不成立 → 整体直接 FAIL；主判只在次级成立且子群 ≥ N_min 时计算。
- null 单位没写：应是「强子群内 cell 级置换 s_gene」（打掉 s_gene↔u_opt 关联），不是 seed 间符号检验；20 seed 怎么聚合成一个 p 也要写。
- **本条 FAIL**。

**4. ACTIVE 值**
- 固定 `0.1` 可作主预注册值：已校准（0.04~0.3 单调饱和、平台 ~+0.19、无 overshoot），0.1 在平台中段，合理。
- 加次级扫描 `{0.04, 0.2}` 作剂量-响应/稳健性即可，不必全扫。
- 「太小无选择压、太大过冲」的担心错位：弱分化阶段**任何** ACTIVE 都给不了 s_gene 选择压（u_opt≈0 → 乘积≈0），这是墙的本质，不是 ACTIVE 调参能解的。ACTIVE 扫描救不了墙，只做稳健性。
- **本条 PASS**（固定 0.1 + 小扫；须注明扫不解墙）。

**5. 待细化 / 隐藏手植**
- **初始场是预成 Turing 斑图 = 隐藏空间模板**。同质 u_opt=0 播种后场会弛豫到近均匀源，但瞬态斑图给早期选择提供空间偏置，这是没声明的瞬态手植。须加「均匀场初始」对照，或明确声明并做场初条件鲁棒性。
- **对照 ACTIVE=0 条件化空转**：ACTIVE=0 下强专才不存在（弱分化），`mean(s_gene×sign | |u_opt|>0.15)` 无分母。对照应改为全群 `mean(s_gene)≈0` + s_gene 分布漂移距离。
- **两个消歧臂缺失**：①ACTIVE=0 下 s_gene 中性漂移距离——校准 T=20000 是否够把 s_gene 从 0 漂开（否则「未涌现」=「没时间漂」）；②正对照——强分化 ±0.3 已播 + s_gene=0、ACTIVE>0，若 s_gene 被选到 +1，则「鸡生蛋第二半」成立；只有它失败才真指向墙。
- **byte12 突变核实现**（第 1 条）：`mutate` 必须真把 idx==12 纳入对称游走，否则重蹈 byte8 不对称 bug。
- 数值未锚定：mass≥0.15、dip p<0.05、s_gene 的 μ/step、置换 null 单位、held-out seed（不得复用 {100..119}）。
- **本条 FAIL**。

VERDICT=FAIL