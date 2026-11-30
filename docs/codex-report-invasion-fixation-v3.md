**逐条判定**

**① founder confound — PASS**
- `src/bin/cellflesh_invasion.rs` 入侵相仍是「随机选一个 lineage 0 的 resident 细胞 → 改 genome+lineage 为 invader，继承能量与位置」，没有 500 能量 founder 入场，纯血统标记漂变成立。
- 三臂 NoEstablish 同为 7/300，无按臂选择性删失，基线条件干净。四审 PASS 保持有效，无新残留。

**② fitness=1/T 独立验证 — FAIL**
- `N·T≈1638` 不是独立测量，是 harness 自己账本的恒等式：`INJECT_UNIFORM=0.02`（总注入 81.92/tick）+ `metabolic_cost=T×0.05`（`src/cellflesh.rs:36,39`）→ 平衡时 `N=1638/T`。测 `N(T)` 只验证了守恒/平衡实现没写错，验证不了生物学上「fitness∝1/T」。
- 测的是承载量 `N(T)`，不是 per-capita 复制率/选择系数；四审要求的 r(T) 校准仍缺失，`s=T_r/T_i−1` 仍是标签不是测量值。
- 5% 偏差只口头归因「衰变废热+有限格」，未量化：`measure_n` 建了 `Ledger` 却从不读（`src/bin/cellflesh_invasion.rs:112-130`），明明能分解 metabolic/decay 废热却不做，5% 无法被数据坐实。
- 可复现性缺口：源码 `src/bin/cellflesh_invasion.rs` 时间戳 18:53:36 晚于 `target/release/cellflesh_invasion.exe` 18:41:21，当前源码未重编译，`N·T=1561–1576` 没有任何可复现产物。

**③ Wilson CI 中性判据 — FAIL**
- 形式上客观（Wilson CI 无拍脑袋乘数），但中性臂 `fix=2/293` → CI `[0.0019,0.0245]`，半宽 ≈0.0113 是 `1/N=0.0032` 的 3.5 倍、上下界比 13×。它只能排除 p 在区间外，无法区分 `p=1/N` 与 `p≈7.7×1/N`；H0 下「1/N ∈ CI」几乎必然成立，近乎空判。
- 代码没做精确二项检验也没设功效/等价界。单侧 `P(X≥2 | p=1/N)=0.241`、双侧≈0.48——这只能说明「不矛盾」，不能说明「≈1/N」。到位做法：预注册等价边界，并跑足 n_seeds 使 CI 半宽 ≤ 1/N 的预设比例，或对 H0 做双侧精确二项检验并报 p 与宽度比。

**④ 区间报告/删失 — FAIL**
- 代码确实算了 `pf_low/pf_high`（coexist 全算 fix 的夹逼），但最终结果表只列「P_fix 下界」和 fix 的 Wilson CI，上界被丢掉：中性真值 ∈`[0.0068,0.0614]`、mid ∈`[0.8089,0.9215]` 的截断跨度没有进入交付物。
- 「coexist 当删失」只是两点夹逼，不是删失估计（无 Turnbull/区间删失 CI）；`T_comp=15000` 仍把 mid 33/293=11.3% 截在非吸收态。要算真值应跑到 fix/ext 吸收态，或补区间删失估计+CI。

**⑤ 词 vs 数残留 — FAIL**
- 报告未更新：`docs/codex-report-invasion-fixation-v3.md` 为 0 字节；`docs/codex-report-invasion-fixation.md` 仍是旧数（neutral 3/179/111/7→0.0102、s=0.4/0.8、K-I1「≤0.05」）；`docs/cellflesh-first-experiment-findings.md` §九仍写旧 K-I1 `[1/4N,4/N]`。新数字只存在于 code stdout 与评审 prompt。
- prereg 内部不一致：§4 K-I1 已改 Wilson CI，但 §6 偏差表最后一行仍写「K-I1 改『中性 P_fix≈1/N ∈[1/4N,4/N]』」（`docs/PREREGISTRATION-INVASION-FIXATION.md:53`），旧判据残留且与 §4 冲突。
- 「Moran」字样未清：prereg §4 划线行（`:33`）与 §6 表（`:52-53`）仍在；代码已清干净，prereg 未清。

VERDICT=FAIL