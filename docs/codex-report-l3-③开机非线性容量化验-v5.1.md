二审完毕。设计本体不动，只核 v5.1 对四项 FAIL 的修复。结论：K1/K2/K3 到位；K4 有两条会直接污染主判定的硬伤，且两项「非承重必写」实际未落入冻结件。不放水，逐条如下。

**K1（MDE 绑定检验口径）——到位，数字复算无误。**
[预注册](D:/game/game/Life/docs/PREREGISTRATION-L3-子目标3-③开机非线性容量化验.md:9) 与判定行（:25）已改：绑定检验为逐 seed Δ_debias 的精确符号翻转，单侧全正 p=0.00391、7/8 正 p=0.03516、6/8 正 p=0.14453（我逐项复算，与文中 0.0039/0.035 一致），拒绝域写死 p<0.05 即 ≥7/8 正，全文已无「≥6/8」残留。MDE 按绑定检验写：符号检验在 d≈1 功效 0.6298≈63%、d≈0.6 功效 0.3096≈31%，与 v5 FAIL 要求的 63%/31% 完全一致；t 检验 80%/42% 已明确降为「仅参照、不绑定」。此项 PASS。

**K2（S1/S2 矛盾）——到位。**
源码中 p_tot 只取 P1_total/P2_total 两维，summary3 为含 alive 的三维，alive 单独成维；预注册 §4 S1 写明「无独立信息量、只作描述、不得佐证 H_cap」，summary3 跨 cap 只打印数值、S2 alive 禁止解释；输出标签与预注册同步（p_tot/summary3/alive）。与 v5 要求的「拆 summary2/summary3」字面名不同，但实质等价（S1 只用 2 维 P 总量），不算设计变更。唯一小瑕疵是聚合器把 summary3 冠以「S1 summary3」前缀，标签不严谨，但已附「descriptive only, no interpretation」，不承重。此项 PASS。

**K3（账目）——到位。**
§7 探索清单为 5 组（A1 amp1 / A4 uniform / A2 decouple / A2 ESN / A5 cap off），runner 实际跑满 5 组 × 3 seeds（301–303），`metabolic_capacity_nl.rs` 的 `--nocap/--decouple/--esn` flag 均存在。此项 PASS。

**K4（runner + 聚合器 + pilot 日志）——两条硬伤，FAIL。**

1. pilot 会被计入正式判读。runner 的聚合步骤用 `capdose-*.log` glob（[run_cap_dose_official.sh](D:/game/game/Life/eval/run_cap_dose_official.sh:28)），必然吞进 `capdose-pilot-seed7.log`；聚合器只按 cap 差分类 treatment/self-pair（[aggregate_cap_dose.awk](D:/game/game/Life/eval/aggregate_cap_dose.awk:24)），pilot cap 1.5 vs 2.0 被归为 treatment。我用现有两份日志实测聚合器，输出「1 treatment runs, 1 self-pair runs」——即正式跑完会得到 n=9、枚举 2⁹=512，直接违反预注册 n=8、2⁸=256、「pilot 种子 7 仅校准不计入正式判读」三条冻结约束，且打印的规则行仍硬编码「≥7/8」而实际是 9 个样本。修法：聚合器显式剔除 seed 7，或 runner 传显式文件列表。

2. 聚合器打印的 p 不是预注册绑定的那个统计量。预注册冻结的 p 是「符号个数」口径（7/8 正 ⇔ p=0.035）；awk 算的是「带符号和」统计量（:50）：7/8 正且单个负值不大时 pflip=0.0039（与冻结的 0.035 对不上，findings 若照抄该 p 即与冻结定义冲突）；更糟的是角落情形下判诀相反——D=[1×7, −4] 时 mean=0.375>0、7/8 正，按预注册应支持，awk 给出 pflip=0.3906 → NOT_SUPPORTED。判定三条件（p<0.05、mean>0、≥7/8）在日常结果下与预注册一致，但统计量口径不一致 + 角落判诀分叉是真问题。最小修法：pflip 改成计数口径 Σ_{k=pos}^{n}C(n,k)/2ⁿ（无需动设计）。

self-pair 容差 0.005：可接受。同 cap 两臂是逐位确定性同跑，实测 Δ_debias=0（capdose-selfpair-201.log 已入库核对），0.005 只是 sanity 门；虽比 pilot 效应量 0.0061 宽松，但确定性下该门要么精确 0 要么大偏差，不存在被 0.004 级噪声蒙混的风险。不判 FAIL。

**Q4：其余会让冻结失效的文档/代码不一致。**
- Q8 四档口径模板 +「禁词全表」目前只存在于 v5 report，findings 文件不存在，预注册只有一句指针（:71）。正式种子跑之前必须把四档模板和全表物化进 findings 前置段（或预注册正文），否则「前置冻结」是空头。§6 也仍缺 v5 增补的「约 80% 功效」「资源 regime 相同」两条禁词（「同噪声实现」已入 §5）。
- 「P 场漂移仅报告」声称已并入预注册，实际预注册全文无此条目（§4 S5 只有 MC_total/λ/lag 结构），且 `metabolic_cap_dose` 不输出 p1/p2 drift——报告项没有冻结位置，也没有产物来源。
- λ∈{0.1,1,10} 只有 §4 一句，官方管线没有产出该扫描的脚本；「仅报告」会变成无从报告。
- 版本戳：预注册标题仍是「v5 预注册」、状态仍是「待 v5 PASS」、§7 评审指针仍指 v5 report。冻结纪律靠版本标识，跑之前应改为 v5.1。
- 化妆级：awk :83 打印的「self-pair max|d|」实际取第一个 self-pair（sdlt[1]），不是 max；门判定本身正确。

总评：K1、K2、K3 三项修复干净、数字与代码可逐行对上；但 K4 的 pilot 混入判定是必然触发的（不是角落），加上 p 统计量口径与冻结定义不符，以及 Q8 模板/P 场漂移尚未真正冻结，v5.1 不能放行。好在正式种子 101–108 尚未运行，以上全部可在杀线前廉价修复，不需要任何设计变更。

VERDICT=FAIL