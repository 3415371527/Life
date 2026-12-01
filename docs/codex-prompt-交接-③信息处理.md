你是对抗评审（第二路）。只审这份交接文档是否准确、完整、无过度声称、能防沉底。不放水。末行 `VERDICT=PASS/FAIL`。

被审文件：`docs/HANDOFF-③信息处理-2026-12-01.md`。

请对照以下来源逐条核（可读文件）：
- `docs/③-信息处理-穷尽方法研究与最高上限路线.md`（v4）
- `docs/PREREGISTRATION-③-Stage0-预测行动代谢.md`、`-Stage0b-短命斑块拦截.md`、`-Stage0c-弱cue拦截.md`、`-Stage0d-部分cue拦截.md`、`-Stage0d-正对照诊断.md`、`-Stage0e-存活身体与自定位.md`、`-Stage0f-warmup稳态.md`
- `docs/cellflesh-③-Stage0d-official-findings.md`、`-D1-findings.md`、`-D2-findings.md`、`-Stage0e-K0-void-findings.md`、`-Stage0f-K0-void-findings.md`、`docs/cellflesh-③开机非线性容量化验-findings.md`
- `docs/codex-report-③-*.md` 的 VERDICT
- `eval/nl-results/stage0d-official.log`、`stage0d-d1.log`、`stage0d-d2.log`、`stage0e-k0.log`、`stage0f-k0.log`
- `src/bin/metabolic_info_stage0d*.rs`、`metabolic_info_stage0e_cal.rs`、`metabolic_info_stage0f_cal.rs`
- 规则来源：`MEMORY.md` 的 [[decision-process-codex-review]] [[scrutinize-bug-fixes-against-goal]] [[codex-cli-invocation]] [[cargo-proxy-bypass-needed]]

请只审：
1. **数字/结论准确性**：交接里的官方 0d 数字、D1/D2 数字、0e/0f K0 数字、各 codex VERDICT 是否与日志/报告一致？有无错贴/夸大/遗漏？
2. **规则完整性**：决策流程（codex 双审/预注册/杀线/诚实降级/不问用户）、③ 专项硬规则（cue-AR1 在 max、body ablation、C1 诊断、不调任务、不放宽阈值、永不输出 B4、Holm）、防沉底（黑箱/玩具/手植/拟真≠能力）、bug 修前审目标、codex CLI/网络/cargo 代理——有没有漏掉必须遵守的？
3. **目标/阶段成果**：终态目标、五段桥、纲领 v4 的最高上限选择、Stage 0→0f 的时间线是否完整、诚实（尤其 B4/B5 未决、仪器层不可学、VOID 不被写成失败或成功）？
4. **禁词/过度声称**：有没有「身体无用/组织无信息/身体不能补 y/B4 成立/官方结果作废/证明/归因干净」等；有没有把 0e/0f 的 VOID 写成正式结论？
5. **下一步**：Stage 0g（周期对齐 K0a、阈值原样、换输入族的 fallback）是否是合法、唯一、无调参的下一步？有没有漏掉「若 1.5 仍不过」的程序后果？
6. **可交接性**：文件/代码/日志/备份地图是否足够让接手者复现并继续？有没有缺失的路径/命令/种子/RNG 口径？
7. 还有哪些必须写进交接的沉底风险/纪律/限制？

逐条结论 + 必须改的项；末行 VERDICT。
