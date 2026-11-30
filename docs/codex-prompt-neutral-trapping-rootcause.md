你是对抗评审（第二路）。不放水。这是中性谱系「低频滞留」根因的二次定位审。只审：①我新假设（能量尺度不一致）对不对、②修法选哪个。逐条 PASS/FAIL，末行 `VERDICT=PASS/FAIL`。

# 已排除的

1. 时间问题（T_comp=100 万 tick = 13.4 万事件 > 固定时间 8.65 万事件，仍 fix=0）。
2. 「死亡→废热」假设（死亡改释放能量给环境后，仍 fix=0）。

# 新根因假设

R\* 平衡态 income = m = 0.30（INJECT_TOTAL=40/N，N=40/0.30=133）。但复制需要「阈值 0.2 + 代谢 0.30 = 0.50」> income 0.30 → 平衡态细胞能量只够代谢（0.30），不够复制（0.50）→ 无周转 → 中性谱系卡低频。

即 `threshold(0.2) + metabolism(0.30) > income(0.30)`，能量预算闭合不了。这也是为什么「尺度统一（threshold 0.2）」没救回来——我把 threshold 从 5.0 降到 0.2，但 threshold+metabolism 仍 > income。

# 三个修法（请裁决）

- **修法 1**：`income ≥ threshold + metabolism`。改 INJECT_TOTAL 或代谢尺度，让平衡态细胞有盈余复制。但 R\* 平衡 income=metabolism 恒成立，改 INJECT_TOTAL 只改 N 不改 income/metabolism 比。
- **修法 2**：`threshold` 改「盈余」口径——复制在代谢**前**判，threshold = 盈余（energy > metabolism + ε），复制成本从盈余扣。即把「复制阈值」从「额外成本」改成「代谢后盈余门槛」。
- **修法 3**：重新定能量尺度，让 threshold + metabolism ≤ income（如 metabolism 0.1、threshold 0.05、income 0.15）。

# 请判

1. ① 新根因（threshold+metabolism > income，平衡态无盈余复制）对不对？还是我又漏了（比如 income 不是 m 而是别的稳态）？
2. ② 修法 1/2/3 选哪个？修法 2（复制判在代谢前、threshold=盈余）是不是最贴近「细胞攒够盈余才分裂」的生物学语义？
3. ③ 有没有第四条路（如「代谢只对活细胞、复制是死→生直接耦合不耗额外能量」= 回到纯 DB 模型 + 资源只设承载量）？
4. ④ 有没有「只写词没写数」残留？

VERDICT=
