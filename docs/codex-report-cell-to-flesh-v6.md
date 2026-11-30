**逐条判定**

- **K0a — PASS（有软词残留）**
  - `PREREGISTRATION-CELL-TO-FLESH.md:27`、`PREREGISTRATION-CELL-TO-FLESH.md:51` 的三签名已不再出现 `Grid`/`Ledger`，`&mut` 只到 `CellState`/`CellBalance`，这是对 v5 硬伤的真根治。
  - 但 `PREREGISTRATION-CELL-TO-FLESH.md:24` 写的是「不 pub，**或**签名根本不出现」——这是「或」，不是「且」。必须写成「Grid/Ledger 定义在 harness 侧且对 substrate 依赖闭包不可达，且三签名不含这两个类型」，否则同 crate `pub(crate)` 或共享 `types` crate 仍可命名到类型。软判词要改成硬边界。

- **K0b — FAIL**
  - `PREREGISTRATION-CELL-TO-FLESH.md:52` 只有「Neighborhood=4 邻居快照、CellBalance=本格余额、无全局聚合方法存在」三句定义，没有钉死这两个类型的字段/引用。
  - 若 `CellBalance` 内部是 `&Ledger` 或 `(ledger_ref, idx)`、`Neighborhood` 内部是 `&Grid + 坐标`，签名白名单就被穿透。必须写成具体类型（`CellBalance(f64)` 或密封 newtype，`Neighborhood` 按值拷贝 4 格），并加 CI 断言：这两个类型不含 `Grid`/`Ledger` 字段、不实现任何全局聚合方法。

- **K0c — PASS（强制面已类型级，CI 词残留）**
  - `PREREGISTRATION-CELL-TO-FLESH.md:39`、`PREREGISTRATION-CELL-TO-FLESH.md:53` 把 `μ,r_inject,r_decay,D,L0` 声明为 `const`，`const` 是编译器强制，暗路①（参数动态变）真正被堵死。
  - 残留：CI 断「无 `let mut` 重赋值」仍是 grep，且措辞过宽——harness 主循环必然有合法 `let mut`（计数器/累加器），会误伤；也抓不到 `let` 遮蔽。应改成「编译期无 `static mut`、`Params` 关联常量不可变 + 一条 compile_fail 用例尝试改写参数」。

- **K0d — FAIL（还是 grep，不是类型级）**
  - `PREREGISTRATION-CELL-TO-FLESH.md:54` 的「签名不得接收 measure 返回类型」是正确意图，但执行面又是 `CI grep 命中 measure import 即 FAIL`——改名、内联计算、类型别名、helper 传递全部绕过。这正是 v5 点名的黑名单模式，只是从 K0a 挪到了 K0d。
  - 「输出只准进日志/产物 sink」没有类型级 sink：没有定义 `LogSink`/`ProductSink` 类型，也没断言 measure 只能被 sink 消费。harness 仍可据 measure 做保留/淘汰而 CI 抓不到。

**五条暗路逐条核**

- ①参数动态变 — **堵死**（`const` 编译器强制）；K0c PASS。
- ②substrate 自写 select — **堵死**（签名没有可迭代集合；局部邻域比较仍在白名单内，不算漏）。
- ③tick 读全局聚合 — **堵死**（`Grid`/`Ledger` 不进 substrate 签名），前提是 K0a 的「或」改「且」。
- ④harness 用 measure 做保留/淘汰 — **仍漏**（K0d 是 grep + 无类型 sink）。
- ⑤改名打分绕过 K5/K6 — **仍漏**（K0d 只 grep `measure` 名，改名的打分器、从 `Grid` 直接算分再喂 `keep/eliminate` 不命中；K5/K6 自认只兜底）。

**K4① — FAIL（不够可执行）**

- `PREREGISTRATION-CELL-TO-FLESH.md:59` 有了「逐位相等、连续 T=1000 tick」，但缺：冗余编码定义（码率/拷贝数）、consensus 输出的可观测类型（解码位还是原始位）、注入位点/哪个拷贝/第几 tick、试次与种子数。没有这些，「逐位相等」没有比较对象，runtime 断言仍写不出来。

**只写词没写数/断言的残留**

- K0b：无 `CellBalance`/`Neighborhood` 具体类型与「不含 Grid/Ledger 字段」断言。
- K0d：无 sink 类型断言，`measure` 消费者钉死仍靠 grep。
- K4①：缺编码、注入、采样三组数字；consensus 输出不可观测。

VERDICT=FAIL