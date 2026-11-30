# 复审结论

**Verification basis**
- 静态读码：`crates/cellflesh-harness/src/lib.rs:1189` 已是 `(r - prev_range).abs() / prev_range < 0.01`，并保留 `mature_streak >= 3`。
- 实跑修复后的 release 测试二进制（`cellflesh_harness-…exe` 编译时间 21:59:09，晚于 `lib.rs` 修改 21:59:04，确认含修复）：`形态素` 两个测试 **2 passed / 0 failed**，`par_map` 确定性测试也通过。
- 独立 Node 复刻同参数 solver（同 SplitMix64 种子、同显式 Euler 离散）验证停时与幅度。

**Q1 — `.abs()` 是否解决两条死路**
- 停时假阳性：旧式 `(r-prev)/prev<0.01` 在噪声塌缩期把「下降」当稳定。复刻 seed 0 早期轨迹：rel 依次 0.956/0.216/0.085/0.060/0.038/0.0089/0.0136…，下降期全部 >1%，streak 只到 1 即被重置，未误判；真实 mature 在 tick 1.92e6。
- 超预算死路径：saturation ~1.78–1.92e6（seed 0/1/2/7），距 5e6 预算约 2.6x 余量；Rust 内 20 seed `par_map` 全 assert mature 通过。死路径消除。

**Q2 — 是否真验证非线性饱和**
- 是。复刻轨迹：200k→1.6e6 tick 期间 rel 恒为 4.57%/check（对应 λ≈4.47，与线性分析一致，纯指数增长期）；1.6e6 后 rel 单调降到 0.97%→0.91%，mature 在 range≈0.90–0.92 的非线性平台触发，峰 m=1、k=2π、5σ 显著、Moran 重排 p<0.01。
- 噪声底部存在一次近失（seed 0 在 60k tick streak=1），但 |s|<1% 窗口宽约 48 tick，远小于 10000 tick 采样间隔，3 连误判在数学上不可达；`streak>=3` 是有效防线。

**非阻断 caveats**
- 测试未在代码里断言绝对幅度（如 `range > 0.5`），「饱和」目前由停时判据间接保证；建议加显式 amplitude floor 防未来回退。
- `k≈2π` 断言与 `m²+n²==1` 冗余（k 由 m,n 同源推出），无额外信息量。
- 关闭自催化测试串行跑满 5e6 tick，是耗时大头（约 3 分钟），属性能问题非正确性问题。
- 你报的 range≈0.79 与我的独立复刻 ~0.91 有出入，但同为 O(1) 饱和量级，不影响 gate 结论；建议把实测幅度写死进断言。

VERDICT=PASS