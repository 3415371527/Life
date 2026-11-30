我先把仓库翻到底了，结论基于实际代码与历史裁决，不基于叙述。

**已核实的事实**
- 本 reframe 的 PREREG 在 `D:\game\game\Life\docs\PREREGISTRATION-CELL-TO-FLESH.md`，§0 即你这段 reframe。
- `reaction_diffusion.rs`（Gray-Scott）、`cellular_automaton.rs`（Conway）、`lsystem.rs`（海龟解释）、`boids.rs`、`evolve.rs`（55KB，Genome/Phenotype/POET/MapElites/NoveltyArchive）确实都在 `D:\game\game\Life\src`，且在 `lib.rs` 只是 `pub mod`，没接进同一闭环。
- 但 `evolve.rs` 是 fitness-first：`fitness(genome, food_supply, max_ticks)`、`fitness_coupled`、`fitness_efficient` 全是显式标量 oracle——它本身已是一个进化闭环，只是闭环里灌了打分。
- `D:\game\game\Life\docs\codex-report-spatial-e1.md` 对 placeable size14 判 PASS，但保留两条：curated 子语言、`distinct_tasks≥2` 用同解克隆凑出。E2/E3 报告不在工作区，无法核实。
- 历史裁决：`D:\ClaudeCode\cyber-life-rust\docs\RULES.md` 已判「全生物仿真 FAIL」；`UNACHIEVED.md` 记录 E/A/记忆/QD 四线全死在「需要 novel 假设或有 trivial 糊弄通道」。

**1. reframe 是否成立 / 是不是真的换了问题**
结论：PASS（换问题成立，但有一句假命题要改）。

- 「显式打分函数」和「物理基板里的持久/复制」是真实的两类问题：前者是 hand-authored objective 上的搜索（演化计算），后者是 emergent selection 的动力学（人工生命/evo-devo）。这不是换个说法重蹈死路，是换问题类。你对「给脑打分」这条线的尸检是对的。
- 但「细胞的世界没有打分函数」在唯一要紧的意义上是假的：持久/复制的微分速率本身就是隐式 fitness，自然选择就是一个 fitness 函数，只是它由守恒物理事后结算。你把设计师的手从「目标函数」挪到了「动力学参数」——衰变率、能量注入、扩散系数、网格拓扑、变异算子。这些不是自然，是你的选择。
- 「窄的真」的宿命不是「给脑打分」，是「有限手写任务族 + 有界搜索」。你自己的 E1 证明：在手写世界里 BUE 也能搜出复合抽象 placeable size14；窄是因为任务族有限。物理基板只是拿到「无界任务生成器」的一种方式，不是唯一、更不是自动充分。
- 修正后才成立：把「无打分」改成「无显式目标函数，选择由守恒动力学隐式结算」，并把每个物理参数当待证伪假设，不当「自然」。

**2. OEE 是否半死 / 终态是否注定无限期 / 上界**
结论：FAIL（作为终态判据不成立，不是方向不成立）。

- 事实：OEE 在学界是未解且半停滞的开放问题。Tierra/Avida/Polyworld/Chromaria/POET/MAP-Elites 拿到的都是 weak open-endedness；strong OEE（最小种子→无界长复杂度/功能）至今没有任何人造系统做到。天花板就在这，你判断正确。
- 可达成性上界分两层：weak OEE 已被 novelty search/POET/MAP-Elites 证明可达，你的基板拿到它是周-月级工程；strong OEE 是开放问题，把它当 PASS 门 = 把没人做成的开放问题当可验收目标。
- 致命点：你 §4 的判据「新颖性/复杂度不封顶」是极限陈述，任何有限观察只能得到「N 代内没饱和」，永远推不出「不封顶」；「谁塞打分就判 FAIL」是纯净度规矩，不是测量。L3 只有 kill-line、没有 pass-line——和 A/E 线被判死的病是同一种。
- 应改为 kill-line 制：新颖类数滑动窗单调下降→死；复杂度轨迹被饱和曲线拟合且 R² 高→死；账本不守恒→死（假生长）；另加 Eigen 误差阈 `L ≈ ln(s/μ)`——基因组长到阈值必然误差灾难，「复杂度不封顶」在无防错/区室化机制下是物理假命题，必须当显式可测变量处理。

**3. 最小可验证雏形对不对 / 缺什么 / 第一步造什么**
结论：FAIL（方向对，缺关键件，第一刀错）。

- 缺的关键件：守恒账本逐 tick 平衡到机器精度（否则「凭空长结构」造假 L1）；复制不得是手写必胜规则（「能量攒够→分裂」= 隐藏 fitness，必须 von Neumann 式：复制需正确组装、变异更常破坏、环境能饿死它）；复制保真度/误差阈（否则复杂度封顶是机制必然）；「分化」要可数定义（亚群专司能量 vs 专司结构，且由基因差异解释），否则血肉雏形靠肉眼幻觉。
- 第一刀不要全栈：只造 64×64 守恒网格（扩散+源+汇+衰变）+ 一个手播最小复制体 + 一条 kill-line——「无打分、无必胜分裂规则下，该谱系能否持久、能否被变异出的其他谱系按持久性自然取代」。账本不守恒=当场 FAIL；只有手播基因组能活=零结果，不是 PASS。L2/L3 在这条线跑通前不碰。

**4. 已有地基哪块最该用、哪块干扰**
结论：PASS（地基存在且可复用，附干扰清单）。

- 最该用：`cellular_automaton.rs` 当「基因=局部规则表→全局结构」的发育引擎，但要换成通用生长 CA（现在是 Conway）；`reaction_diffusion.rs` 当代谢/扩散/形态发生基板，但要重写成守恒版（Gray-Scott 无守恒无基因）。
- 次该用：`evolve.rs` 的 NoveltyArchive/MapElites/POET 当 §4 的测量仪表，绝不当代选择信号——它 fitness-first，是最大污染源。
- 干扰/错层：`lsystem.rs` 是全局字符串重写，适合枝/植物发育，对网格细胞实心组织是错编码，只做次要对照；你提的 `morphology`（在 cyber-life-rust）是 20 格的 perceive/emotion 玩具脑层，本仓库对应体层是 `soma.rs`（单个体稳态），两者都不是网格物理。

方向（隐式物理选择）是真换问题、地基也真存在，但两个操作性环节——终态的正向不可证伪判据、以及雏形缺守恒/反硬编码/误差阈——都没过审。照现状提交，会把这四线死因（不可证伪判据 + 隐藏手写）换个皮重演一遍。修 Q2 的 kill-line 制和 Q3 的守恒账本+非必胜复制+误差阈后，再报。

VERDICT=FAIL