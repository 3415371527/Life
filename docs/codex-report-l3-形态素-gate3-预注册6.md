核对仓库完成：`docs/PREREGISTRATION-L3-子目标2-形态素-gate3.md` 已是 v6 全文，pilot 二进制 `src/bin/cellflesh_gate3.rs` 与 `crates/cellflesh-harness/src/lib.rs`、`crates/cellflesh-substrate/src/lib.rs` 的机制（`u_local=field.u[i]−u_mean`、`|u_opt−u_local|≤0.25`、`MUTABLE_MASK` 只 byte8、`repl_by_uopt` 按亲代 u_opt 分箱）与 v6 描述一致。逐条裁决如下。

**逐条裁决**

1. **FAIL（半闭合）** — 「实现态率混杂」确实被避开了：μ=0 入侵 + Δf 频率符号检验不再用共演化的 `repl_by_uopt/末态计数`，方向正确。但「数字缺」远未闭合，且 K-G3-3 是**全新实验臂、pilot 从未跑过**：pilot 只做了共演化 μ=0.01 主臂，没做 μ=0 入侵，故 W=2000、u_opt=−0.2、各 1/4、Δf 阈值全是拍脑袋，不构成「pilot 回填常数」。`W=2000` 与 `Δf=f_spec(T)` 的 T/W 混用、f_spec 分母（专才/总活格还是专才/(专才+通才)）未定义、2000 tick 饱和后 f_spec 回落的风险未处理。

2. **FAIL（方向对、口径缺）** — match_frac 直测「正偏好格在 spot、负偏好格在 gap」，确比 Moran's I 更贴斑图，方向闭合。但 0.6 阈值**不是 pilot 回填**（pilot 只有 signMoran=0.85，没有 match_frac 实测）；「空间重排」重排什么、保持什么不变（u_opt 标签在活格上随机置换？活格位置固定？）未写，cline 对齐斑图的假阳性能否被排除完全依赖这个未写明的实现；`sign(0)归负` 与 (a) 的 `±0.05` 边界分裂，且把残余通才在 spot 一律记为 mismatch，系统性压低 match_frac。

3. **FAIL（c1 修好，主臂不干净）** — 两点对：u_opt 是种子输入、μ=0 无搅拌，避开了「事后 fitness 轴」；c1 判据从「r 与 u_opt 无关」改为「专才优势消失」，且选 u_opt=−0.2（|−0.2|<0.25 在窗内）不再触发 d=5 阶跃。但 K-G3-3 受控入侵本质是 K-G3-1 几何面积（gap>transition）的动力学重述，**非独立证据**；「冻结图案（不共演化）」意味着 `advance_morphogen` 不跑、细胞分泌 (0.02,0) 对场的反馈被静默关掉——这是**未标手植的机制消融**（gate2 的「分泌→场演化」耦合被摘除）；c1 写「通才 fitness 最高」不准（d=5 下两者都在窗内、fitness 相同），「Δf≤0」无统计口径（20 seed 全部？均值？符号检验？随机漂变下约半数 seed 会 Δf>0）。

4. **FAIL** — 固定 T1=10000 消除了 v5 的「r 平台化→循环」，臂 a/b 同 seed 同时刻也对。但臂 c 的**身份仍未定**：「r 对 N(t) 线性回归取残差」是一种去趋势方法，不是一条独立的 run——主臂去趋势还是独立 run 没写。更致命：臂 a 的 r 漂移仍混淆「standing variation 被平稳选择筛选的收敛暂态」与「fitness 景观自身非平稳漂移」，固定 T1 不解决这个区分；若冻结场下平稳选择照样把 standing variation 推向冻结场 argmax，臂 b 也会漂，合取会空判。「漂 = r 残差箱间位移 >0.05=0.2×场SD」把无量纲复制率 r 锚到场的 SD，量纲牵强，「箱间」是哪两个箱也未写。

5. **PASS（方向）** — 20% 比 v4 的 5% 稳，且有 pilot 依据（~40%/~30% 有余量），单就阈值而言成立。保留三点：pilot 口径是 `|u_opt|>0.1`（`specialist_frac`），主判改成 `±0.05`，口径漂移未标 delta；pilot 仅 3 seed，40%/30% 方差大；**μ=0.001 臂会死在这条杀线上**——μ=0.001 每复制 0.008 bit，T=20000≈200 代共约 1.6 bit/lineage，u_opt 偏移 <0.01，根本到不了 ±0.05 的 20% 分群门槛。μ=0.001 臂的身份（主判/诊断）必须写明，否则低 μ 臂必然 FAIL。

6. **FAIL（数字缺 + 静默漂移 + 漏标仍在）** — 汇总：K-G3-3 的 W/T、f_spec 分母、c1 统计口径、饱和处理；match_frac 的重排方案与 0.6 依据；K-G3-5 臂 c 身份与「箱间位移」定义；pilot 播种是棋盘格 `(x+z)%2`（确定性）而主跑写「均匀同质 1/2」、K-G3-3 播种是 `x%2` 交错（确定性纹理，与斑图可能有假相关），两处口径漂移未标；「冻结场关分泌反馈」未标消融；K6「μ=0.01 下 ≥0.9」未见 pilot 实测（pilot 二进制未打印 heredity），是 gate2 旧值而非回填。

VERDICT=FAIL