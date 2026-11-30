你是对抗评审（第二路）。不放水。这是对五审（v5 → VERDICT=FAIL，硬伤=签名把 `&mut Grid/&mut Ledger` 全量递给 substrate、自称白名单实为 grep 黑名单）的修正复报 v6。只审：**K0 是不是真从「黑名单」变成「类型级能力白名单」了**，逐条 PASS/FAIL，末行 `VERDICT=PASS/FAIL`。规格在 `PREREGISTRATION-CELL-TO-FLESH.md` v6。

# 五审点名的根，v6 已改

**K0 签名根治**（五审：`fn tick(&mut Grid,&mut Ledger)` 把整张世界递给 substrate = 全局读后门）：
- 签名改为 **`fn tick(&mut CellState, &Neighborhood, &mut CellBalance)`**、**`fn replicate(&Genome, &Neighborhood, &CellBalance)`**、`fn develop(&Genome, &mut CellState)`。
- `Grid`/`Ledger` 全类型对 substrate **不 pub**（编译器强制，非 grep）——substrate 里这两个类型名不存在，手写 `for i in 0..64 {for j in 0..64 {grid.get(i,j)}}` 编译都过不了。
- 架构二分：harness（可信、不进化）拥有 Grid/Ledger、只做固定物理 + 逐格调 substrate；substrate（进化）只做本格局部决策。区分「够不够能量复制=本格余额（合法）」vs「比别人 fit=看不到别人（类型上不可能）」。

**K4 检测器①**：给数——注入单 bit 翻转后 consensus 输出与注入前逐位相等、连续 T = 1000 tick。

**K0c**：全部自由参数 `μ,r_inject,r_decay,D,L0` 声明为 `const`（`Params`），CI 断言无 `static mut`/`let mut` 重赋值，grep 作用域 = `src/substrate/**` + harness 主循环。

**K0d**：measure 只读，输出只准进日志/产物 sink；`keep/eliminate` 签名不得接收 measure 返回类型；CI grep keep/eliminate 调用点命中 measure import 即 FAIL。

# 请判

1. K0 现在是不是真「类型级能力白名单」——substrate 编译期拿不到 Grid/Ledger 全类型，只能拿到本格+4 邻居+本格余额？五审点名的五条暗路（①参数动态变 ②自写 select ③读全局聚合 ④harness 用 measure ⑤改名打分绕过 K5/K6）现在哪条还被编译器/断言堵死、哪条还漏？
2. K4① 的「逐位相等、连续 1000 tick」够不够可执行？K0c/K0d 的 const 冻结 + 消费者钉死，还有没有软判词残留？
3. 还有没有「只写词没写数/没写断言」的？若有，点名。
4. 若都到位：VERDICT=PASS（可开始造基板）；若仍 FAIL：逐条点名怎么改。

VERDICT=
