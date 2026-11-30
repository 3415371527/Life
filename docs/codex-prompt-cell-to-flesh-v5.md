你是对抗评审（第二路）。不放水。这是对四审（v4 → VERDICT=FAIL）的修正复报 v5。只审四审点名的三处残留修没修死，逐条 PASS/FAIL，末行 `VERDICT=PASS/FAIL`。规格在 `PREREGISTRATION-CELL-TO-FLESH.md` v5。

# 四审点名的三处残留，v5 已改

**① K3 渐近线取法**：
- 曲线族 = {logistic, Michaelis-Menten}，**linear 无渐近线、从族里移除**（不再出现「AIC 选 linear 时判死无定义」）。
- 渐近线 = logistic→载量 K、MM→Vmax（明确写了）。
- ε 改为相对偏差 `|y − A|/A ≤ 0.01`，A = 该曲线渐近线。

**② K4 逼近阈值 + 防错可执行检测器**：
- 逼近 = `|L − ln(s)/μ| / (ln(s)/μ) ≤ 0.05`（有数）。
- 三机制检测器（禁止目测）：①冗余拷贝+多数投票 = 注入单 bit 翻转、行为不变；②区室膜隔离 = 连通分量检测（膜分量包围基因区）；③校正 = μ 作用后 revert 率 > 0。CI/runtime 断言其一存在，否则判无。

**③ K0 从黑名单改白名单 API（根治「换名打分」「measure 读回」）**：
- K0a 白名单读面：tick/replicate 只准读本格+4 邻居局部态+本格账本余额；CI grep 禁 `grid.iter|all_cells|max_by|min_by|sort|sum(|argmax|rank|select|top_k`。
- K0b Ledger 白名单接口：只暴露 per-cell 局部余额读写，**不提供全局聚合方法**（sum/argmax/sort/rank/total 不在 substrate 可见接口）。
- K0c 全参数冻结：`μ,r_inject,r_decay,D,L0` **全部** run 常量，CI grep 其赋值不得读 Grid/Ledger（不只 μ）。
- K0d measure 只读：measure 无 `&mut Grid`/`&mut Ledger` 出口、输出不得回流写路径、harness 不得据其做保留/淘汰（CI 断言）。
- K5/K6 只作兜底、不作唯一防线。

# 请判

1. 三处残留（渐近线、防错检测器、K0 白名单）是否都从「软判词」变成「有数 / 有断言」？
2. K0 白名单 API 现在能否防住四审点名的五条暗路：①r_inject/r_decay/D 动态变 ②substrate 内部自写 select/compare ③tick 读全局聚合 ④harness 用 measure 做保留/淘汰 ⑤改名打分器绕过 K5/K6？还漏哪条？
3. 还有没有「只写词没写数/没写断言」的残留？若有，点名。
4. 若都到位：VERDICT=PASS（可开始造基板）；若仍 FAIL：逐条点名怎么改。

VERDICT=
