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

## ③ 信息处理（本轮刚做完的）

**框架 v2**：形态计算（计算由形态-物理自身完成，无外挂读出）+ 预测处理（目标=对输入场的生成式预测，误差内生）+ RC 降级为测量仪器 + 临界性作机制。

**容量化验结论**（`src/bin/metabolic_capacity_hd.rs`，codex 对抗评审 VERDICT=PASS 三修正已整合）：
- 先纠正：上一轮「预测 AR2 r(t+1)」任务病态（线性任务、原始 AR 滤波已最优、组织态是有损变换）。
- K1：高维没救回记忆。空间场谱近乎平（PC1=全局均值占 36%，之后每 PC ~1%）≈「1 信号方向+511 噪声方向」；spatial 0.68 < summary 0.87。
- K2：瓶颈=单一时间尺度。summary=0.868 ≈ 单一 γ=0.95 积分器理论上限 0.923 的 94%。
- K3：作废重测。交叉积含 94.3% 线性成分；center 后 linear≈0、组织≈0 → 该区间组织是准线性系统（非线性未开机）。
- **诚实口径**：只许说「准线性运行区间 + 均匀标量输入下，高维无增量容量」。**不得说「组织无容量/非线性弱」**——非线性是未开机不是弱。

## 下一步（按优先级，未做）

1. **开机非线性**：低频瞬态脉冲（R 偶发 ≥2/3）触发消费饱和/复制阈值，再测非线性容量——当前 K3 测的是「没开机的非线性」。
2. **空间不均匀资源场对照**：均匀输入激发不了空间模，换空间不均匀输入看谱是否起皱、容量是否涨。
3. 逐延迟 MC_k 曲线 + λ 扫描（λ=1.0 跨 rank 固定是混杂）+ k 延长 200+（linear_reservoir 2.51 被 24 延迟窗压低，真实差距更大）。
4. PCA 谱用 `np.linalg.eigh` 复核（power-iteration 在近退化平谱上数值不稳）。

做任何一条前，先写预注册 + 送 codex 审杀线，再建→测→审→记录→备份。

## 关键文件

- `src/bin/metabolic_capacity_hd.rs` — ③ 容量化验（本轮新增，自包含）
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
