逐条审完，证据链如下。

## 1. 唯一改动 / RNG / 算术 / 泄漏 —— 成立

- 对照 0b v1.8 冻结规格：组织输入 `patch_field + cue_field`、cue 场 `exp(−d(q_t,·)²/(2·3²))` centered at 每 tick 噪声中心 q_t、σ=3。v1.1 §1 恢复 q_t-centered，第 13 行的「不是 true p_k」是纠正声明而非规格——v1.0 的第二改动确实被撤销。控制器唯一改动 = cue 2 维降为 q_t.x，RNG 流逐字沿用（rngC 每 tick 仍抽两轴、y 只进组织场），无新流。
- 58=32+18+1+1+5+1 ✓；568=464+64+40，+21 偏置=589 符号=1178bit=147.25B≤160B ✓；线性 290+5=295 符号=73.75B ✓。y 只经 P1/P2（全局粗+局部 3×3）进控制器，cue_x/E/alive/上一动作均不带 y——无泄漏，且 P 通道正是要测的身体通道。

## 2. body-cue-ablated C2 —— 归因钉死

- 两臂共享同一 q_t.x（精确、逐 tick），组织场里 cue_field 的 x 只是该信号的模糊副本，边际新信息只有 y。因此 C2>ablated+ε 的增量在信息结构上只能来自身体补 y。
- 下行已钉死：ablated 在 Step1 max 九臂之内，C2 必须 > 全 max+ε；「只赢 x-only/贪心、不赢 ablated」必然触发 Step1 失败，且 §5 明文判「不归因身体补 y（最多 cue_x+泛化）」→ B4。无需靠解释兜底。
- 余留一条非承重备注：消融切掉的是整个 cue_field（x+y），没有注册 y-only-body 臂；因 cue_x 精确共享，这不做数，但正式实现时值得在报告里写一句这一信息论论证。

## 3. 六条件 / x-only 实测 / 正式门可达 —— 成立（我独立复算了）

- 我把 `metabolic_info_stage0b.rs` 的 SplitMix64/流抽序/AR1 x-only 逐字移植重跑（只读、无写盘）：18 行与 `stage0d-pilot.log` 逐位一致到 4 位小数，SELECTED=(0.007,0.040) 一致。日志不是手改的，数字是 x-only 代码的真实产物。
- (0.007,0.040) 六条件自洽：rand_med 159∈[125,175] ✓；oracle 15/15 ✓；2.7205−0.6778≥max(0.1356,0.10) ✓；max(贪心,cue)=0.6778>0 ✓；贪心 0.6778>0 代理非预测 max ✓；2.7205−0.1580=2.5625≥0.05 ✓。首过点如报。
- 正式门：max(9 臂 train)≈0.68>0 ✓；ε=max(0.10×0.68,0.05)=0.068，需 oracle>0.748，实测 2.72，余量 2.04，body-ablated 即使比贪心强一截也远够。可达。
- 注意第 6 条件在 18 点全为真（非绑定 sanity 门），绑定项是 1/2/3/4/5——不空集，无新空集路径。

## 4. 剩余项 —— 无承重阻塞，三条 v1.0 杀线全部修掉

非承重残留（建议顺手清）：`stage0d-pilot.log` 表头与二进制/注释仍写「Stage 0b pilot (pre-registration v1.6)」；§4 标题仍写「pilot 7 条件」（正文是 6 条件）；§5 B4 直跳略过 B5 分支（继承 0b 的老残留）；§6 先验估 x-only≈14% oracle、实测≈5.8% oracle，方向保守，反而让第 6 条件更稳。

**正式实现第一条**：冻结 (0.007,0.040) 不调网格，在正式 harness 落地 58 维 C2 与 body-cue-ablated C2 臂（组织输入只 patch_field、cue_x 保留、P 观测取自无 cue 身体），跑 train 601–612 的可行性门 `max(9 臂)>0 且 oracle>max+ε`，通过后才进 exact sign-flip Step1；同批把日志/二进制标签改成 Stage 0d 以保 provenance。

VERDICT=PASS