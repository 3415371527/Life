你是对抗评审（第二路）。不放水。这是「细胞长成血肉」L1 最小细胞闭合的**预注册审**（不是实现审）。只审预注册的设计是否立得住：①「闭合」定义对不对、②发育/代谢两个分歧的裁决对不对、③杀线够不够。逐条 PASS/FAIL，末行 `VERDICT=PASS/FAIL`。

背景：第一实验（细胞汤→竞争性取代核心扎实）已完成，K0 已拆三 crate（types/substrate/harness，compile_fail 坐实）。现预注册 L1（最小细胞 = 基因+发育+代谢+复制，死 = K1/K5/K6）。规格 `docs/PREREGISTRATION-L1-MINIMAL-CELL.md`。

# 现状

- 基因：threshold + 复制标志位（byte4 bit0）。✅
- 复制：replicate（阈值×密度门槛 + 相邻空格）。✅
- 代谢：harness 内联 `threshold×METABOLIC_SCALE`（读 genome，为 R* 竞争加的，非冻结 §3）。⚠️
- 发育：develop 占位 no-op。❌
- 杀线 K1/K5/K6 均已实现（守恒/选择压/遗传性）。

# 闭合定义

```
基因 →[develop] 细胞结构 →[tick] 代谢维持 →[replicate] 复制 → 子代基因
```

# 两个分歧（请裁决）

**A 发育**：K0b 钉死 `CellState = {Empty, Structure}`（二元）。二元下「发育」只能表达「基因→Structure/Empty」= 退化成存活性，与 replicate 的 can_replicate 重叠。
- A1（L1 内闭合）：用 genome 未用 byte5 编码「结构签名」，develop 映射为 cell state，最小非平凡化（仍是二元）。
- A2（发育归 L2）：二元下无真发育；真发育=多细胞体需扩展 CellState，属 L2（C4 分化）。L1 只闭合 基因+代谢+复制。

**B 代谢**：`tick` 签名不拿 genome，所以代谢是 genome 无关固定规则。但现代谢成本=threshold×scale（genome 相关），为 R* 竞争加的。
- B1：代谢归 substrate 固定（genome 无关），threshold 只影响复制。代价= R* 竞争失效（fitness 轴要重找）。
- B2：代谢留 harness 读 genome（现状），tick 永远 no-op。代价= substrate 三签名里 tick 空。
- B3：改签名为 `tick(&mut CellState, &Genome, &Neighborhood, &mut CellBalance)`，代谢 genome 驱动归 substrate。代价= 改冻结 §2 签名，重走 K0 审。

# 杀线

K1（守恒，已实现）/ K5（选择压双臂，已实现）/ K6（遗传性 ≥0.8，已实现）。

# 请判

1. 「闭合」定义（四个函数非平凡 + 基因组驱动 + K6 遗传）对不对？还是漏了什么？
2. A 分歧：二元 CellState 下发育是否退化？该 A1 还是 A2？A1 的「结构签名 byte5」是不是伪发育（换汤不换药）？
3. B 分歧：代谢该 B1/B2/B3？R* 竞争（fitness=threshold）是不是根本不该绑定在「代谢」上（它只是第一实验的入侵 assay 机制），L1 的代谢该是别的？
4. K1/K5/K6 够不够？L1 还要不要「发育确定性」（同基因同结构）或「代谢守恒」（代谢废热可归因）的 L1 特异性杀线？
5. 还有没有「只写词没写数」的残留？

VERDICT=
