你是对抗评审（第二路）。不放水。这是对三审（v3 → VERDICT=FAIL，核心判词「预注册被当名词没当动词」）的修正复报 v4。只审：**上一轮点名的每一个「没给值」项，现在给没给死**。逐条 PASS/FAIL，末行 `VERDICT=PASS/FAIL`。规格在 `PREREGISTRATION-CELL-TO-FLESH.md` v4。

# 三审点名的空值，v4 已逐个填死

- **K0b 矛盾 + 不可执行**：`tick(&mut Grid, &mut Ledger)`、`replicate(&Genome,&Neighborhood,&Ledger)`——账本改为**显式 `&Ledger` 参数、非全局 static**（解决「读账本」与「无全局标量」矛盾）；CI grep `src/substrate/**` 命中 `use crate::evolve|measure` / `static mut` 即 FAIL。
- **K0c 同义词 + 暗路**：token 表扩到 `fitness|score|reward|objective|gradient|novelty|bias|boost|prefer|quality|merit|select|rank|tournament|elite|proportional`；μ 为 run 固定常量、grep 其赋值不得读 Grid/Ledger；残余隐藏选择由 K5/K6 行为层兜底。
- **K2**：W = 10000 tick；表型键=(活体总体积, 最长活基因组长度, 单位能量吸收率) 各 log2 分箱；2W = 20000 tick 无新键 = 死。
- **K3**：ε = 0.01；渐近线 = 各拟合曲线（logistic/Michaelis-Menten/linear）的饱和参数，AIC 取最优；R²≥0.95 且 ε 内持续 2W = 死。
- **K4**：防错机制可数定义 = {冗余拷贝+多数投票, 区室膜隔离, 校正} 三者至少一结构可检测，否则判无。
- **K5**：N = 10000 tick；无结构随机基因组（固定「只衰变」规则）持久 ≥ N = 死。
- **K6**：阈值 = 0.8；表型测度 = K2 的同一表型键。
- **C2**：活力测定 = 单种子跑 1000 tick 后结构仍在；各测 100 种子；`P(viable|mutant) ≥ P(viable|wildtype)` 即 FAIL。
- **第一实验**：r_inject ∈ {0.1,1.0,10.0} × r_decay ∈ {0.001,0.01,0.1} × μ ∈ {0.001,0.01,0.1} = 27 组合；N = 100000 tick；种子数 = 10；「自然取代」= 变异谱系持久≥手播、占 ≥50% 活格、手播谱系活格=0，取代路径无显式比较代码。

# 请判

1. 三审点名的每个空值（W、ε、渐近线取法、防错可数定义、K5 的 N、K6 阈值+表型测度、C2 阈值+活力协议、第一实验 N+扫描范围+种子数+自然取代判据、K0b/K0c 可执行化），现在是不是都**有具体数或具体断言**了？
2. 还有没有**仍只写「预注册」没写数的**残留？若有，点名是哪一条。
3. K0 三层现在能不能防住「换名打分」和「measure 读回 tick」两条暗路？还漏什么暗路？
4. 若都到位：VERDICT=PASS（可开始造基板）；若仍有 FAIL：逐条点名、怎么改。

VERDICT=
