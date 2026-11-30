你是对抗评审（第二路）。不放水。这是对六审（v6 → VERDICT=FAIL）的修正复报 v7。只审六审点名的四件残留修没修死，逐条 PASS/FAIL，末行 `VERDICT=PASS/FAIL`。规格在 `PREREGISTRATION-CELL-TO-FLESH.md` v7。

# 六审点名的四件，v7 已改

**K0a「或」→「且」**：`Grid`/`Ledger` 定义在 harness 侧、**且**对 substrate 依赖闭包不可达、**且**三签名不含这两个类型（三者同时成立）。

**K0b 钉死具体类型**：`CellBalance = pub struct CellBalance(f64)`（密封 newtype，只装一个数）；`Neighborhood = pub struct Neighborhood { n,s,e,w: CellState }`（按值拷贝 4 格）；两类型在独立 `types` crate 定义、不依赖 harness，字段清单不含 `Grid`/`Ledger`、不实现全局聚合方法。

**K0d 类型级 sink（非 grep）**：`trait Sink` + 具体 `LogSink`/`ProductSink`；`measure` 返回 `Report`，其字段私有、只有 Sink 有构造/读取通路；`keep/eliminate` 签名只收 `(CellState, CellBalance)`、不收 `Report`（类型上不可传）。

**K4① 补全数字**：3 拷贝/位（码率 1/3），consensus 输出 = 3 拷贝多数票解码位，注入 = 固定位点翻转 3 拷贝中 1 个，注入前后 consensus 逐位相等、连续 T = 1000 tick、试 100 种子。

# 请判

1. 四件残留（且、具体类型、类型级 sink、K4①数字）是否都从「软判词」变成「有数/有类型断言」？
2. K0b 的 `CellBalance(f64)`/`Neighborhood{4×CellState}` 在独立 types crate 定义，能否物理上堵死「struct 里藏 &Grid/&Ledger」的穿透？还漏什么？
3. K0d 的 `Report 字段私有、只有 Sink 有通路、keep/eliminate 不收 Report`，能否堵死「harness 据 measure 做保留/淘汰」？还漏什么？
4. 还有没有「只写词没写数/没写类型断言」的残留？若有，点名。
5. 若都到位：VERDICT=PASS（可开始造基板）；若仍 FAIL：逐条点名怎么改。

VERDICT=
