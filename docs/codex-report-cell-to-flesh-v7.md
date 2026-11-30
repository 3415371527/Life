**逐条判定**

- **K0a — PASS**
  - 「或」已改「且」，三条件并列成立（`PREREGISTRATION-CELL-TO-FLESH.md:32`），三签名（`:27-29`）确实不含 `Grid`/`Ledger`，签名干净。
  - 残留：`PREREGISTRATION-CELL-TO-FLESH.md:32` 的「编译器强制：substrate 里 `Grid`/`Ledger` 类型名不存在」仍是词，没有可执行机制。补一条 `compile_fail`（substrate 里 `use harness::Grid` 必须编译失败）+ crate 拓扑断言（`types` 依赖闭包不含 harness）。

- **K0b — PASS**
  - `CellBalance(f64)` 密封 newtype + `Neighborhood{n,s,e,w:CellState}` 按值 4 格 + 独立 `types` crate，物理上能堵死「struct 里藏 `&Grid`/`&Ledger`」：字段类型里没有引用、没有坐标、没有可逃逸的全局句柄。
  - 前提要立住：`Grid`/`Ledger` 只在 harness crate、`types` 零 harness 依赖、substrate 只依赖 `types`。这三点现在只是声明。
  - 残留：`CellState`/`Genome`/`Offspring` 三个签名类型未钉死；`PREREGISTRATION-CELL-TO-FLESH.md:34` 的「不实现任何全局聚合方法」「不依赖 harness」仍是词级断言，需 `cargo tree`/dep-graph 检查或 compile_fail 用例落地，否则只剩 grep。

- **K0d — FAIL**
  - `Report` 私有 + `keep/eliminate` 只收 `(CellState, CellBalance)` 只堵了「把 measure 结果当参数传」这一条路，类型级 sink 比 v6 的 grep 强，但没堵死整体。
  - 漏 1：`trait Sink` 未密封。harness 可自己 `impl Sink` 拿回 `Report` 读取通路；`LogSink`/`ProductSink` 的数值产物若 harness 可读，也能回读 measure 值做保留/淘汰。必须 sealed（`trait Sink: private::Sealed`，`Sealed` 在审计 crate 内不可被 harness 命名），且 sink 产物单向（append-only 输出，不给 harness 可编程回读通道）。
  - 漏 2：六审点名的暗路⑤没关死。`keep/eliminate` 签名不堵 harness 在自己的控制流里用自写全局打分（它持有 `Grid`/`Ledger`）决定 keep vs eliminate；`PREREGISTRATION-CELL-TO-FLESH.md:22`「只做固定物理」仍是词。改法：保留/淘汰原语（`decide(&CellState,&CellBalance)->Decision`）必须由不依赖 harness 的 crate 实现、harness 只按格调用且无其它选择分支；或干脆删掉显式 keep/eliminate，让死活纯由守恒物理结算。
  - `PREREGISTRATION-CELL-TO-FLESH.md:53` 的「harness 不得据 measure 做保留/淘汰 = 编译器保证」是词：编译器只保证 `Report` 传不进 `keep/eliminate`，不保证 harness 不用别的路径做选择。

- **K4① — FAIL**
  - 已补：3 拷贝/位、码率 1/3、consensus=多数票解码位、`T=1000 tick`、100 种子。
  - 仍缺两个可执行数字：注入「哪个拷贝」（`3 拷贝中 1 个`未钉死 copy index，也没写"任意单个拷贝均须不变"）；注入「第几 tick」（一次性注入 vs 每 tick 注入未定义）。「固定位点」也没给具体 bit index（如第 0 位）。这三项不定，runtime 断言仍然写不出比较对象。
  - 改法：钉死「位点=bit 0；拷贝 ∈{0,1,2} 逐拷注入或任意单拷；注入=每 tick 一次；注入前后 consensus 逐位相等、窗口 T=1000 tick、100 种子」。

**只写词没写数/断言的残留点名**

- `PREREGISTRATION-CELL-TO-FLESH.md:32` —「编译器强制」无 compile_fail/dep 检查。
- `PREREGISTRATION-CELL-TO-FLESH.md:34` —「不实现全局聚合方法」「不依赖 harness」无 dep-graph/compile_fail。
- `PREREGISTRATION-CELL-TO-FLESH.md:53` —「只有 Sink 有构造/读取通路」未密封、「harness 不得据 measure 做保留/淘汰 = 编译器保证」是词。
- `PREREGISTRATION-CELL-TO-FLESH.md:58` — K4① 缺拷贝 index、注入 tick、位点 index。

VERDICT=FAIL