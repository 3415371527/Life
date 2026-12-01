逐条核对了 v1.6 与仓库事实（非只信 changelog）：

**1. 构造器唯一性 + 与仓库一致 + 三流首抽可重算**

- 文档 `new(seed): state = seed.wrapping_add(0x9E3779B97F4A7C15)` 与仓库 `crates/cellflesh-harness/src/lib.rs:654-655` 逐字一致；我抽查了 `src/bin` 下全部 14 处本地重实现（metabolic_*、morph_sorting），构造器全部为 `seed.wrapping_add(GOLDEN)`，仓库内无第二口径（`eval/probe` 是 mulberry32 探针尺，`cellflesh_scan` 是 Lcg，均非本文三流，无冲突）。v1.5 的"首抽差一个常数"歧义已消除。
- next() 的 6 个操作与仓库逐行一致（常数组、移位量、除法 `(z>>11)/2^53`）。唯一措辞残留：文档写 `state += GOLDEN`、两处乘法未标 wrapping，而仓库是 `wrapping_add/wrapping_mul`。这不构成承重：文档已锚定"与仓库旧实现一致"，且 u64 模 2^64 是无歧义语义，`+=`/`*` 只有包裹一种可解释值；照 Rust 直译会 panic（debug）而非静默产出错误序列，实现时不可能"悄悄走错"。
- 三流起点 `(ep_seed ^ salt) + GOLDEN mod 2^64` 逐位确定；抽序（rngP 先 px 后 py；rngC 先 x 后 y、每轴两次 next、σ=3、cos；rngR 每 tick 一次、floor(5u)）均逐字固定。我用 BigInt 逐字复刻 §1.1 对 ep_seed=901 重算：rngP 首两抽 0.49415334461739369 / 0.47715699091924146 → px=31, py=30；rngC 四抽 → q_x=−3.598088926558, q_y=1.623116825764；rngR 首抽 0.64813145723109911 → a=3。三流首抽由本文唯一重算，成立。

**2. 承重阻塞**

- v1.5 的唯一承重已钉死，本文范围内未发现新的承重阻塞。§1.1 与 §6 对同一 RNG 的定义互相一致；`((5.0*u) as usize).min(4)` 与 §6 的 `floor(5u)` 在 u∈[0,1) 上等价，无冲突。
- 上述 wrapping 措辞为**非承重笔误**，建议顺手把 `state +=` 改为 `state = state.wrapping_add` 与两处乘法标注 `wrapping_mul`，但不阻塞。

**承重杀线**（以下任一条出现即回退 FAIL，可单点爆破）：① 实现时构造器写成 `state = seed`（或任何偏离 seed+GOLDEN 的起步）；② 三流任一抽序变动（px/py 换序、Box-Muller 改 sin、每轴抽数≠2）；③ next() 除法不除以 2^53；④ rngP/rngC/rngR 共享状态或 salt 变动。

**若 PASS，第一条实现做什么**：按 §1.1 逐字实现 SplitMix64（GOLDEN 构造器、包裹算术、2^53 归一化）→ 建三流 `SplitMix64(ep_seed^0xF00D/0xBEEF/0x5EED)` → 按抽序生成并冻结 pilot 9–13（ep_seed=s*100+ep）的斑块表 `(T_k,p_k)` 与 cue 噪声，随即跑 18 点校准，不得先动正式 train/test。

VERDICT=PASS