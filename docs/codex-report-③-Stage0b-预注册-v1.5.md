三处转换逐条核对完毕，仓库旧实现与 §1.1 全文比对、并对 pilot 首集做了数值实证。结论如下。

**1. 三处转换逐条**

- next() 域：修掉。§1.1 逐字 `(z>>11) as f64/(1u64<<53) as f64 ∈[0,1)`，与 [metabolic_capacity_nl.rs](D:/game/game/Life/src/bin/metabolic_capacity_nl.rs:35)、[metabolic_cap_dose.rs](D:/game/game/Life/src/bin/metabolic_cap_dose.rs:26) 完全一致（top-53/2^53）。无剩余读法。
- 斑块 uint64→格：修掉。`((next()*64.0) as usize)%64`、先 px 后 py、k=0..2 共 6 抽，截断=floor、%64 恒等，自洽唯一。
- cue uint64→N(0,3²)：修掉。cos 型 Box-Muller、`u1=max(next(),1e-12)` 先于 u2、x 先 y 后、每轴两抽、`q=p+3.0z`，与 [metabolic_capacity_nl.rs](D:/game/game/Life/src/bin/metabolic_capacity_nl.rs:357) 的 gauss 逐字一致（TAU=2π、clamp 1e-12、cos 型）。唯一。

但三处共同依赖的 SplitMix64 构造器初始化仍未写：§1.1 自称“全算法（逐字）”，实际只有 next() 半部。仓库全库是 `new(seed)=seed.wrapping_add(0x9E3779B97F4A7C15)`（[nl.rs](D:/game/game/Life/src/bin/metabolic_capacity_nl.rs:28)、[dose.rs](D:/game/game/Life/src/bin/metabolic_cap_dose.rs:19)，约 15 个文件同口径）；而 §1.1 逐字文本是经典 SplitMix64（state=seed）。两种忠实读法首抽相差一个 GOLDEN，mix 是双射 → 之后每一抽全部不同。“唯一可复现、无剩余读法”在流级不成立，“与仓库旧实现一致”只对 next()/gauss 成立、对构造器不成立。

**2. 条件 1/2/4**

否，仍不能由本文唯一重算。条件 1 依赖 rngP+rngR、条件 2 依赖 rngP、条件 4 依赖 rngC，三流首抽都随构造器读法改变。实证 pilot 首集（s=9,ep=0，seed=0xF389）：读法 A（字面 state=s）首抽 u=0.17117988→px=10；读法 B（仓库 state=s+G）u=0.28525175→px=18。首个斑块中心即不同，15 条生存序列/中位、oracle 轨迹、gate(贪心,cue-AR1) 全部漂移。v1.4 杀线（15 个 ep_seed 的生存序列及其中位必须仅凭本文由任意两个忠实实现重算出同一结果）在构造器处原样复发。

**3. 承重杀线（只列承重阻塞）**

- SplitMix64 构造器未钉：§1.1 需补一行 `SplitMix64(seed)：state = seed.wrapping_add(0x9E3779B97F4A7C15)`（或明写 state=seed），并声明 rngP/rngC/rngR 三流构造都按此执行。未钉前，文档字面读法与仓库实现互异，条件 1/2/4 的 pilot 数值不可唯一重算。

其余已检项（抽序、四个常数、σ=3、max(1e-12)、floor(5u) 映射、三流独立、ep_seed 一一对应）无新矛盾；三处转换公式本身已钉死，缺口只剩构造器一行。

VERDICT=FAIL