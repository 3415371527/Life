核对完仓库：`docs/PREREGISTRATION-L3-子目标2-形态素-gate3.md` 与提示一致，且 gate2 的机制 A 门控是 `|u_local−u_opt|≤0.25`（`U_WIDTH=0.25`）、`u_local=field.u[i]−u_mean`。据此裁决如下。

**逐条裁决**

1. **FAIL** — Moran's I 只测「正偏好格聚集」，不测「聚集是否贴住 u 场斑图」。单 cline（u_opt 半场正、半场负）同样给高 Moran's I，照样通过，所以 cline 漏洞只是换了地方、没闭合。需补 s(u_opt) 与 u_local 的 bivariate Moran/重叠指数/按 spot 身份条件的共定位检验。另有硬伤：空格（无细胞格）的 s 未定义——排除空格还是 s=0？后者会被占用格局污染；rook 置换域、单侧 p、tie 处理也未写。

2. **FAIL** — 双解离方向对，但 **c1 判据写错**：d=5 平场下 `u_local=0`，门控 ON 要求 `|u_opt|≤0.25`，`|u_opt|>0.25` 的专才直接不能复制 → r(u_opt) 是阶跃，不是「无关」。c1 必须改为「专才优势消失（通才 r≥专才 r）」，否则 c1 必自相矛盾；还要验证 c1 共演化中分泌没把 d=5 重新图案化。c2：门控 OFF 只有做到「只关 gating 谓词、fitness≡1，突变/分泌/扩散逐位不变」才是干净消融；若换成另一套复制动力学，仍是混淆，需钉到代码级。

3. **FAIL（部分闭合）** — `clamp u,v` 到快照确实解决 v4「弛豫到平场」矛盾，这点 PASS。但快照/介入不足：介入时间用「r 平台化」判据是数据依赖的（每 seed 不同），而且先由 r 定快照、再拿 r 判漂，循环；臂 a/b 必须同 seed 同时刻、与主臂共演化场对齐；臂 c 身份不清（主臂去趋势还是独立 run？）。

4. **PASS（方向）** — 17/20 + binomial CI 比 20/20 稳。保留：Fisher 必须单侧 p、处理 p=0/tie，并按 μ 臂分开（0.001 与 0.01 各自 ≥17/20、各自 Fisher），否则弱臂会稀释合并 p。

5. **PASS（有保留）** — 「机制/臂/统计量冻结、只回填常数」符合纪律。前提必须写明：pilot seed 与推断用 20 seed 不相交，且常数在主跑数据揭盲前冻结；否则「回填 K6 基线/场 SD」就是窥视主跑数据。

6. **FAIL（未细化数字 + 静默漂移仍在）** — 清单：byte8 与 v1「byte8..12=u_opt[4]」的编码是否变更未标；byte8→u_opt 解码、`sign(u_opt)>0`、2bit 粗量化定义未给；μ 单位与 bit 选取分布未写（per bit per 复制 vs per tick）；K-G3-3 的 r 定义、箱界（固定/分位）、置换单元、Fisher 按臂合并未写；K-G3-1「d=5 箱形拒掉」的量度与 gate1 斑点指标复用未写；K1/K6 公式未给；τ 从 v1 Kendall 改 v5 Spearman 未标为 delta；K-G3-4 聚类算法/null 自举未写；μ=0 下 Moran 方差为零如何跳过未写。

VERDICT=FAIL