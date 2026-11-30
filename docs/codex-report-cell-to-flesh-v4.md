# 对抗评审（第二路）· v4 复报

审的是 `D:\game\game\Life\docs\PREREGISTRATION-CELL-TO-FLESH.md`（5731B，标题 v4）。结论先行：**多数空值已填死，但「渐近线取法」和「防错可检测协议」两处仍软，K0 三层防不住点名的那两条暗路**。

**逐条判（问题 1）**
- W — PASS：K2 钉死 `10000 tick`，`2W=20000 tick` 无新键=死。
- ε — PASS：K3 `ε=0.01` 有数。
- 渐近线取法 — FAIL：文件只写「当前值在渐近线 ε=0.01 内」，**没写各曲线怎么取渐近线**；logistic→载量、MM→Vmax 都靠猜，而 **linear 根本无渐近线**，AIC 选到 linear 时判死条件无定义。你摘要里「渐近线=各拟合曲线饱和参数」这句话**不在 v4 正文里**。
- 防错可数定义 — FAIL：集合给了（①冗余拷贝+多数投票 ②区室膜隔离 ③校正，三者至少一），但**「结构可检测」没有检测协议/CI 断言**，仍是软判词，实施者想怎么「可检测」都行。
- K5 的 N — PASS：`N=10000 tick`。
- K6 阈值+表型测度 — PASS：`<0.8`、表型键「同 K2」。（小残留：一致率采样窗口/跨代未钉，不升级）
- C2 阈值+活力协议 — PASS：`1000 tick` 后结构仍在、`各 100 种子`、`P(viable|mutant)≥P(viable|wildtype) 即 FAIL`。
- 第一实验 N+扫描+种子+取代判据 — PASS：`100000 tick`、27 组合、10 种子、`持久≥手播 ∧ 占≥50% 活格 ∧ 手播活格=0`，无显式比较代码。
- K0b 可执行化（窄义）— PASS：签名 + `use crate::evolve|measure / static mut` grep 可执行。
- K0c 可执行化（窄义）— PASS：μ run 常量 + μ 赋值 grep 可执行。

**残留「只写词没写数」点名（问题 2）**
- K3 渐近线取法（同上，最硬）。
- K4 「活基因组长度**逼近** `ln(s)/μ`」无数值距离阈值；「**结构可检测**」无协议。
- K6 「一致率」采样窗口/相邻代还是跨代未钉死（次要）。
- C3 「主序列」定义仍软（次要，不在本次点名清单）。

**K0 三层能否防住两条暗路（问题 3）— 不能**
- 换名打分：**防不住**。K0a 是枚举黑名单，改成 `energy/pressure/persistence/thrive/suitability` 或 Unicode 标识符即绕过；K0b 只禁 import/static，禁不了 substrate 内部自写 `keep/kill` 选择；K0c 只管 μ。
- measure 读回 tick：**防不住**。K0b 只禁 substrate import measure，**没禁 measure import substrate**，也没钉死 measure 输出谁消费；harness/主循环可用 novelty 输出做保留/淘汰。更关键：`tick(&mut Grid, &mut Ledger)` 现在**显式把可读的 &Ledger 递给 substrate，等于把全局读回又开回给它**，正是「measure 读回」的等价通道。
- 漏的暗路：①`r_inject/r_decay/D` 按 Grid/Ledger 动态变=隐性打分（K0c 只审 μ）；②substrate 内部自写 select/compare、不 import evolve/measure；③tick 读 &Ledger 全局聚合驱动更新；④harness 用 measure 输出做复制/淘汰；⑤改名打分器会让 K5/K6 都不触发（遗传性高、随机体死得快），行为层兜底抓不住。

**怎么改**
- K3：明确 `logistic→K(载量)、MM→Vmax`；linear 无渐近线，写明「AIC 选 linear ⇒ 该组合按未封顶处理（K3 不判死）」或从曲线族移除 linear；ε 定为相对偏差 `|y−A|/A ≤ 0.01`。
- K4：给「逼近」数值（如 `|L−ln(s)/μ|/(ln(s)/μ) ≤ 0.05`）；给三种结构的可执行检测器（冗余=注入单点翻转看输出不变；膜=连通分量包围检测；校正=μ 作用后 revert 率>0），加 CI/runtime 断言，禁止目测。
- K0 根治：放弃纯黑名单。①钉死 Ledger API 只允许 per-cell/局部余额，禁全局 `sum/argmax/sort/rank`；②tick/replicate 只许读局部 Neighborhood+本格账本，CI 禁 `grid.iter()/all_cells()/max_by/sort`；③K0c 扩展到**全部**自由参数 `μ,r_inject,r_decay,D,L0` 都是 run 常量、不得读 Grid/Ledger；④钉死 measure 为只读观察、输出不得回流写路径、harness 不得据其做保留/淘汰；⑤K5/K6 只作兜底，不作唯一防线。

VERDICT=FAIL