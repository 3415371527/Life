# 已废弃（v3 判据产物）

这些文件由 `cal-stat.mjs` 的 v3 判据生成，**判据已被 v4 取代**：

| 文件 | 废弃原因 |
|---|---|
| `pilot-CAL-FWER-indep.json` / `pilot-CAL-FWER-corr.json` | v4 改用 `cal-fwer.mjs`：每世界 N=2e6 + Beta⁻¹(0.99;x+1,N−x)≤α（codex 详版）。旧版 N=20000 分辨率不足。 |
| `pilot-CAL-MAXT-R-lowpower.json` | v4 的低功效场景不再单列；`cal-maxt.mjs` 的 200 sim 已含设计场景，低功效结论并入 `24` 的诚实边界。 |

保留原因：审计链（旧结论 → 为何被推翻）。
