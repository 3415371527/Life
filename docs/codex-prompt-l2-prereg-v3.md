你是对抗评审（第二路）。不放水。这是 L2 多细胞发育预注册 v3 的**三审**（一审 FAIL→A2/B2/C1 重写，二审 FAIL→换机制）。只审：①二审 5 条 FAIL 是否真正修复、②新机制「类型自主分化」是否自洽可操作、③还有没有「只写词没写数」。逐条 PASS/FAIL，末行 `VERDICT=PASS/FAIL`。

规格 `docs/PREREGISTRATION-L2-MULTICELLULAR.md`（v3 已重写）。

# 背景（关键代码现状）

- `cellflesh-types/src/lib.rs`：`CellState { Empty, Structure }`（K0b）；`Genome([u8;8])`；byte0-3 复制阈值、byte4 bit0 复制标志、byte5 代谢率（已占用）。
- `cellflesh-substrate/src/lib.rs`：`tick(state, genome, nb, balance)` 代谢；`develop(genome, state)` **空占位**；`replicate(genome, nb, balance)` **无 parent state 参数**，返回 `Offspring { genome }`（无 state 字段）。
- harness 侧 `grid.state` 存 CellState、`grid.genome` 存 Genome、`grid.energy` 存能量；`replicate` 由 harness 对每格调用，子代放 `first_empty_neighbor`。

# v3 核心改动（对二审）

1. **废弃「发育步 × 方向」**（二审 B/C 的核心否决），改**类型自主分化**：`child_type = table[parent_type]`，byte6 = 4 条目×2bit 类型转移表（4 态 DFA），byte7 = 种子初始类型。
2. **类型本身就是发育状态**（无需外部计数基因）；`replicate` 加 `parent: CellState` 参数；`develop` 非占位（种子初始类型）；`Offspring` 加 `state` 字段。
3. **C4 数字化换法**：砍 Cramér's V/MI（二审 D 判误用），换「类型集 S + 类型数 K」直接计数；敲除=置恒等表（identity），K≥2→K=1。
4. **「功能差异」给数字 = 0**（本层标签分化，无行为差异），「同质 blob」= K=1。

# 请判（prereg §5 四问）

1. **A**：`{Empty, Type0..3}` 4 细胞类型够 C4 吗？「功能差异=0（标签分化）」作为第一实验的自洽边界成立吗，还是循环论证？
2. **B**：byte6 分化表（4 条目×2bit 类型转移）编码闭合吗？有没有「发育步」悬空或新的未定义量？byte7 种子类型自洽吗？
3. **C**：`child_type = table[parent_type]` 是否真写出「可数分化」（非阶段计数伪分化）？是否消除「北优先」与 C4②「与谱系/位置无关」的自相矛盾？
4. **D**：C4 三检验（K 计数、类型集互异、位置无关、B 次同集）可操作吗？有无「只写词没写数」残留？
5. 还有没有二审没抓到的、新的自相矛盾或过度声称？

VERDICT=
