**逐条结论**（审的是 `D:\game\game\Life\docs\PREREGISTRATION-CELL-TO-FLESH.md` v2 与 `codex-prompt-cell-to-flesh-v2.md`，并已对源码 `cellular_automaton.rs` / `reaction_diffusion.rs` / `evolve.rs` / `lsystem.rs` / `soma.rs` / `morphology_demo.rs` 逐条核实）

**Q1 — PASS**
- 核心假命题已撤：`PREREGISTRATION-CELL-TO-FLESH.md:10` 明确承认「没有打分函数」在唯一要紧的意义上是假的，换成「无显式目标函数 + 隐式结算」。这是真修正，不是话术。
- 残留一处要改：同句「选择由守恒动力学隐式结算」仍把选择归因给守恒——守恒只是**账本约束（必要非充分）**，不产生选择。真结算机制是「有限资源 + 局部物理 + 差异持久/复制率」。建议改成「选择由有限资源下的局部物理动力学隐式结算，守恒是账本约束、不是选择机制」。
- 「动力学参数=待证伪假设」成立，但目前只是贴标签：这些参数还没有接到任何 kill-line 上（见 Q3 的真实失败线）。

**Q2 — FAIL**
- 把「不封顶」正向极限删掉，换成 K1–K4，方向对；但原 §4 第 3 条「零目标函数 / 谁塞打分就 FAIL」被**整条删掉且没有替代**，这是净倒退——那正是全程序最承重的一条，不能删，只能机器化。
- K0（你要的机器断言）应这样落地：
  - 静态符号禁令：CI 测试 grep `substrate/`、复制与 tick 路径，凡出现 `fitness/score/reward/objective/gradient/novelty`（novelty 只准在 `measure/` 模块）即 FAIL。
  - 签名断言：tick/复制函数签名必须 `fn tick(&mut Grid) -> ()`、`fn replicate(&Genome, &Neighborhood) -> Option<Offspring>`，只读（基因、局部态、守恒账本），编译期不可见任何全局标量。
  - 结构断言：进化循环里不得出现 `select/rank/sort_by(fitness)/proportional_select/tournament/elite` 回灌到「谁复制」；`NoveltyArchive/MapElites/POET` 与 tick/复制路径编译期不可达（独立 `measure` 模块或 feature gate）。
- K3 仍不可用：`复杂度`未定义测度（体长？基因组长？模块数？），`饱和曲线`家族未预注册（logistic？Michaelis-Menten？），`R² 高`无阈值、无窗口 → 这条仍是事后拟合，原「A/E 判死」的病换个皮。
- K4 公式错：`L≈ln(s/μ)` 应为 `L≈ln(s)/μ`（阈值 ∝ 1/μ，量纲是碱基数；`ln(s/μ)=ln s−ln μ` 量纲错且对 μ 的依赖错了）。`s`（主序列优势度）与 `μ`（每位每代错误率）未定义，「防错机制」也未可数定义——照现在写法永远触发不了。
- K2 弱：「新颖类数」依赖 NoveltyArchive 的离散化参数，「单调下降」窗口未定，既过严又含糊。
- K1 缺流量平衡：有源/汇时全局总量并不守恒，须定义恒等式 `Δ(能量+结构)=注入−汇出−废热` 再断言到机器精度。

**Q3 — FAIL**
- C1（`:25`）方向对，但同 K1，需补「源/汇存在下的流量平衡恒等式」，否则「逐 tick 平衡到机器精度」不是良定义。
- C2（`:26`）方向对，但「von Neumann 式」会被误读成全通用构造器（几十年工程，第一刀必死）。须写明是最小版「子代由父代基因编码的局部装配规则从环境物质构建、无内建分裂规则」；「变异更常破坏」要机器断言：预注册活力测定，`P(viable|mutant) < P(viable|wildtype)` 且阈值预注册。
- C3（`:27`）公式同 K4 错（`ln(s/μ)→ln(s)/μ`），`s`、`μ`、`防错机制`未定义，不能当「显式可测变量」。
- C4（`:28`）定义可接受，但「由基因差异解释」无检验协议：需「敲除/互换基因→专化消失」「专化与基因型相关而非谱系/位置」的预注册统计检验。
- 最小实验的 kill-line（`:54`）**不够**：「零结果非 PASS」不是 kill-line，是**非决策**——既不触发「死」也不给下一步，等于把「不达成就一直探索」的无界循环重新放回来。必须预注册：
  - 真实失败线：参数扫描全域内**手播谱系也无法持久 N 代** → 动力学假设被证伪 → 换动力学参数（这才是「死=换机制」）。
  - 真实通过线：存在**变异产生的非手播谱系**持久 ≥ 手播且被自然取代，且取代路径无显式比较代码。
  - tick 数、种子数（≥10）、注入/衰变/扩散/变异率的扫描范围全部预注册。

**Q4 — PASS**
- 事实全部核实：`cellular_automaton.rs` 确为 Conway（B3/S23）、`reaction_diffusion.rs` 确为 Gray-Scott（无守恒无基因）、`evolve.rs` 确有 `fitness*`/`NoveltyArchive`/`MapElites`/`Poet`（fitness-first 属实）、`lsystem.rs` 确为全局字符串重写、`soma.rs` 确为单个体稳态、`morphology` 确在 cyber-life-rust 且是 20 tick 的 perceive/emotion 玩具脑层。
- 唯一注记：「只当测量仪表、绝不当选择信号」本身仍是口头规矩，必须靠 Q2 的 K0 结构断言封死，否则它和「谁塞打分就 FAIL」一样不可执行。

**还该设没设的 kill-line**
- K5（选择压非空）：无结构随机基因组也能持久 → 死。没有这条，「持久」是免费的，L1 的「持久」判据形同虚设。
- K6（遗传性可测）：子代表型与亲代相关低于阈值 → 死（变异纯噪声、无累积，不是进化）。

VERDICT=FAIL