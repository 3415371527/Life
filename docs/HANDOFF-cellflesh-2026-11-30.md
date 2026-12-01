# 交接：细胞血肉（cellflesh）主线 · 2026-11-30

> 这是终态目标主线（开放进化 × 脑）。接手人先读这份 + `MEMORY.md`（尤其 [[cell-to-flesh-unified-goal]] [[cell-flesh-l3-metabolic-ecology]] [[cell-flesh-3-info-processing-capacity]]）。MC 身体（AYANE）那条线见 `docs/HANDOFF.md`（11-26，已封板的历史里程碑）。

## 一句话现状

五段桥 ①② 扎实落地，③ 信息处理定义好了（v2：形态计算+预测处理）但**容量化验=负结果**——组织高维空间态无 reservoir 容量，瓶颈是「单一代谢时间尺度」，不是维数。③ 的下一步不是加维数，是让组织动力学本身变富（异质时间尺度/临界性/让非线性开机）。

## 终态目标（钉死，勿动摇）

开放进化 + 会思考会进化有情感记忆审美认知好恶的脑 + 脑自主长出新组织。**脑 = 开放进化的产物（telos），不是另一条线。** 一切技术选择以五段桥判据，不死不休不糊弄。

## 五段桥状态

| 段 | 状态 | 关键结论 |
|---|---|---|
| ① 开放进化 | ✅ L3 三部分全通 | incompatible optima + shear 流 → 稳定共存，复现 Uppal & Vural |
| ② 形态发生 | ✅ 全通 | 同型分选 + 界面交换 |
| ③ 信息处理 | 定义 v2 + 容量化验负结果 | 见下节 |
| ④ 认知（记忆/预测） | 未开工 | codex：③④ 合成闭环最小任务，不单独做 ③ |
| ⑤ 进化-认知反馈环 | 未开工 | 情绪/审美是 ⑤ 晚期产物，不是 ④ 同层加项 |

## ③ 信息处理（2026-12-01 更新：v1 容量结论已修正；cap 剂量主实验收口）

**框架 v2**：形态计算 + 预测处理 + RC 仅作测量仪器 + 临界性作机制。

**v1 旧结论（`metabolic_capacity_hd.rs`）部分作废**：单对 (3,7) + P 场读出 + raw-512 ridge 的「准线性、无增量容量」不成立。三处更正：①死亡格点累积 r → 出生爆发饱和（均匀输入 sat≈2.6%），「非线性未开机」错；②单对检验功效不足；③raw-512 ridge 数值病态；④漏掉 alive 计数载体（不在 P1/P2 场）。

**v5.1 主实验（`metabolic_cap_dose.rs`，codex 设计 5 轮 + 结果 2 轮审，最终 PASS）**：
- 设计：同输入/同 seed/共享 PCA 基/共享标准化/共享残余化；cap 2.0 vs 1.5 配对 8 seeds；主判据 sp10 的 Δ_debias 符号计数检验。
- **结果：NOT_SUPPORTED**。mean Δ_debias=−0.02595（sd 0.02053），1/8 正，符号单侧 p=0.9961；8 个里 7 个 Δ<0（方向未预注册，仅描述）。
- p_tot Δ=+0.0276（8/8）由 u=min(r,cap) 构造必然产生，不承载证据；summary3（含 alive）禁解释。
- K0 仪器 PASS（taps=0 且 Δ=0、lr Δ=0、self-pair Δ=0、sat/漂移/conv_res 全过）。
- 绝对 QMC：ref>shift99 8/8、test 7/8（辅助仅报告）。
- **诚实口径**：「本工作点下收紧 cap 未带来 sp10 QMC 的可测相对提高（NOT_SUPPORTED）；不支持『cap 是 sp10 QMC 的来源』，也不排除其他剂量/指标下存在。」
- 探索（3 seeds）：低幅/均匀下 alive QMC 明显（0.173/0.078 vs null 0.018/0.015）；amp5 下 sp10≈0.075（各自 PCA 基，不可与主实验共享基比）；nocap≈cap；decoupled≈null；ESN64≈35（组织低约 3 个量级）。
- 详见 `docs/cellflesh-③开机非线性容量化验-findings.md`；预注册 v5.1；codex `-v5.2.md`（设计 PASS）与 `-results2.md`（解读 PASS）。

## 下一步（按优先级，未做）

1. **阈值/计数载体独立预注册**：alive 载体在低幅/uniform 下有可测 QMC（探索性）；需多 seed、共享基、decoupled/shift null；禁止跨 cap 解释 alive。
2. **修正 v1 findings**：把「准线性、无容量」限定到「单对读出 + P 场」，补 QMC 全对扫描结果。
3. 若继续 cap 机制：同工作点 cap 操纵（更细剂量/软饱和）或直接测 copy 阈值消融；当前只证「相对不提升」。
4. 空间不均匀资源场 + PCA eigh 复核（v1 遗留）。

做任何一条前，先写预注册 + 送 codex 审杀线，再建→测→审→记录→备份。

## 关键文件

- `src/bin/metabolic_capacity_hd.rs` — ③ v1 容量化验（旧，部分作废）
- `src/bin/metabolic_capacity_nl.rs` — ③ v2 QMC 全对扫描 + 探索（cap/nocap/decouple/ESN/uniform）
- `src/bin/metabolic_cap_dose.rs` — ③ v5.1 主实验（cap 剂量配对、共享基、配对 null）
- `src/bin/metabolic_pulse_probe.rs` — 脉冲参数/饱和率校准探针
- `eval/run_cap_dose_official.sh`、`eval/aggregate_cap_dose.awk`、`eval/run_capacity_nl_explore.sh`、`eval/aggregate_explore.awk` — 正式/探索运行与聚合
- `src/bin/metabolic_*.rs`（chain/discrete/pilot/prediction/shear/transport）— ① 代谢生态各实验
- `src/bin/morph_sorting.rs`、`src/bin/cellflesh_gate3.rs` — ② 形态发生/gate3
- `crates/cellflesh-types|substrate|harness` — K0 三 crate（零依赖/只 types/types+substrate，268 测试绿）
- `docs/PREREGISTRATION-L3-*.md` + `docs/codex-{prompt,report}-l3-*.md` — ③ 及之前的预注册+codex 全套

## 跑法

```bash
export PATH="/d/AiMiss/cache/cargo/bin:$PATH"   # cargo 在 AiMiss cache
export HTTP_PROXY="" HTTPS_PROXY="" ALL_PROXY="" NO_PROXY="*" http_proxy="" https_proxy="" all_proxy=""  # 清代理直连
cd "D:/game/game/Life"
cargo run --release --bin metabolic_capacity_hd    # ③ 容量化验
cargo test                                         # 全仓测试
```

## codex 双审（决策规则：每个选择都送）

```bash
CODEX="/c/Program Files/WindowsApps/OpenAI.Codex_26.1117.4957.0_x64__2p2nqsd0c76g0/app/resources/codex.exe"
cat docs/codex-prompt-*.md | "$CODEX" exec --skip-git-repo-check -m deepseek-v4-pro -o docs/codex-report-*.md -
```
注意：版本目录会自动升级（路径里的 `4957.0` 失效时用 `ls ~/.codex/.sandbox-bin/` 或 WindowsApps symlink 找新版本）；必须 `-m deepseek-v4-pro` 覆盖 stale 的 `gpt-6.2-sol`。prompt 首行「你是对抗评审（第二路）。不放水。…末行 VERDICT=PASS/FAIL」。

## 纪律（不可违）

- 源头保护：基板+基因编码+隐式选择先 codex 审+杀线冻结再往下建。
- 每步：预注册 → 建 → 测 → 审（codex）→ 记录 → 备份。
- 修 bug 前先审「修它是否助攻克终态目标」，尤其 codex 出的 bug 要再审；「把死判活/活判死」污染源头是唯一必修红线。
- 每步送 codex 后，整合结论、改过度声称，再落定。

## 本轮已落盘

- commit `2ea3b29d`（③ 容量化验：bin + 预注册 + findings + codex prompt/report）。
- 备份 `life-cellflesh-③容量化验-2026-11-30.tar.gz`。
- memory 新增 [[cell-flesh-3-info-processing-capacity]]。
