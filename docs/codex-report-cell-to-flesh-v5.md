# 对抗评审（第二路）· v5 复报

审的是 `D:\game\game\Life\docs\PREREGISTRATION-CELL-TO-FLESH.md` v5。结论先行：**K3 修死，K4 修一半，K0 自称白名单实为黑名单——三条暗路（②③④⑤）原样洞穿。** 不放水。

## 逐条判定

**① K3 渐近线 — PASS**
- `D:\game\game\Life\docs\PREREGISTRATION-CELL-TO-FLESH.md:43` 已做到：linear 从族里移除（AIC 选 linear 的无定义分支消除）；logistic→载量 K、MM→Vmax 写死；ε 定为相对偏差 `|y−A|/A ≤ 0.01`，A 绑定为该曲线渐近线。有数、有明确取法，四审此条已封死。

**② K4 逼近阈值 + 防错检测器 — FAIL**
- 逼近数值 `|L−ln(s)/μ|/(ln(s)/μ) ≤ 0.05` 已给，此半条 PASS。
- 检测器 ②③ 可执行：连通分量检测（膜分量包围基因区）、`μ 作用后 revert 率 > 0` 都有可断言的判据，PASS。
- 检测器 ① `注入单 bit 翻转、行为不变`（`:44`）仍是软判词：**「行为不变」无数值/无判据**——比什么？输出逐 bit 相等？状态轨迹距离 0？持续多少 tick？不定义就无法写 runtime 断言。未修死。

**③ K0 白名单 API — FAIL（硬伤）**
- `D:\game\game\Life\docs\PREREGISTRATION-CELL-TO-FLESH.md:35` 的 CI 执行面仍是 **token 黑名单**（`grid.iter|all_cells|max_by|...`），不是能力白名单。改名 `energy/pressure/thrive`、手写 `for i in 0..64 { for j in 0..64 { grid.get(i,j) } }` 均不命中，四审点名的「换名打分」原样绕过。
- `:36` 签名 `fn tick(&mut Grid, &mut Ledger)`、`fn replicate(&Genome, &Neighborhood, &Ledger)` **把整张 Grid / 整本 Ledger（还带 &mut）递给 substrate**，与 `:35`「只准读本格+4 邻居+本格账本」自相矛盾。K0b 声称 Ledger「不提供全局聚合」毫无意义——substrate 拿到 `&mut Ledger` + per-cell 读接口，自己写两层循环就能求和/取最大。这是 v4 原样点名的洞，v5 没改。
- `:37` K0c 参数集补全（μ,r_inject,r_decay,D,L0）这半条 PASS，但执行仍是「赋值行 grep 不得读 Grid/Ledger」：间接经 helper 读、改字段/改 const 性，grep 抓不到，且 grep 作用域未写。
- `:38` K0d 只断言 measure 自身无 `&mut Grid/&mut Ledger` 出口；**harness 端「不得据 measure 做保留/淘汰」没有任何断言/grep**，消费者侧仍未钉死。

## 五条暗路逐条核

- ① `r_inject/r_decay/D` 动态变 — **半封**。参数集齐了，但强制仍是 grep，间接读写/改字段可绕过。
- ② substrate 内部自写 select/compare — **未封**。`&mut Grid`/`&mut Ledger` 全量可变入口 + 黑名单可绕过。
- ③ tick 读全局聚合 — **未封**。签名直接把全量状态给 substrate，黑名单防不住手写循环。
- ④ harness 用 measure 做保留/淘汰 — **未封**。只禁 measure 的 `&mut` 出口，没禁 harness 消费 measure 输出。
- ⑤ 改名打分器绕过 K5/K6 — **未封**。K0a 仍是黑名单，改名即绕过；K5/K6 明言只作兜底，v4 已证行为层兜底抓不住高遗传性的改名打分器。

漏的就是一条：**没有真正的能力白名单**。substrate 不应能看见 `Grid`/`Ledger` 完整类型，只应拿到 `Neighborhood` + 本格句柄，靠模块可见性（编译器强制）而不是 grep。

## 仍漏的「只写词没写数/断言」

- K4 检测器 ①「行为不变」——无数值判据。
- K0a 白名单——无正向断言，执行面仍是黑名单 token。
- K0d harness 端——「不得据 measure 保留/淘汰」无 CI 断言。
- K0c「run 固定常量」——未强制 `const`，grep 只查赋值行、未定作用域。
- （次级，非本轮三处）C3「主序列」定义、K6 一致率采样窗口/跨代仍未钉；K3 复杂度里「最长活基因组」无量纲/单位（L0=64 固定时该项恒值）。

## 怎么改

- K4①：`注入后 consensus 输出与注入前逐位相等、或状态轨迹距离 = 0，连续 T tick`，给数字。
- K0a/K0b 根治：签名改为 `fn tick(&mut CellState, &Neighborhood, &mut CellBalance)`、`fn replicate(&Genome, &Neighborhood, &CellBalance)`；substrate 模块可见性不暴露 `Grid`/`Ledger` 全类型（编译器强制，不靠 grep）。
- K0c：自由参数声明为 `const`，CI 断言无 `static mut`/`let mut` 重赋值，并写明 grep 作用域为 `src/substrate/**` 与 harness 主循环。
- K0d：钉死 measure 输出消费者——只允许进日志/产物 sink；保留/淘汰函数签名不得接收 measure 返回类型，CI 对 keep/eliminate 调用点 grep `measure` import。

VERDICT=FAIL