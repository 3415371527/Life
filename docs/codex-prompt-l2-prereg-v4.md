你是对抗评审（第二路）。不放水。这是 L2 多细胞发育预注册 v4 的**四审**（一审 FAIL→A2/B2/C1；二审 FAIL→换机制；三审 FAIL→改 rigor）。三审已判机制 PASS（A/B/C 机制），本轮只审：①三审 5 条 FAIL 是否真正修复、②能量模型钉死后数字是否自洽可操作、③有无新的自相矛盾或过度声称。逐条 PASS/FAIL，末行 `VERDICT=PASS/FAIL`。

规格 `docs/PREREGISTRATION-L2-MULTICELLULAR.md`（v4 已重写）。

# 关键代码现状（harness 能量结算，逐条真实）

- `replicate` 检查 `balance >= max(threshold, REPLICATION_COST) * (1 + DENSITY_COST*occupied)`，DENSITY_COST=0 → 门槛=max(threshold,0.1)。
- 子代放置：`grid.energy[parent] -= REPLICATION_COST(0.1)`；目标空格能量 → 废热；`grid.energy[child] = 0.0`（子代能量 0）。
- `first_empty_neighbor` = n→s→e→w 固定顺序。
- `mutate`：μ=0 时仍逐 bit 调 rng 但无位翻转 → 基因组不变，rng 不影响轨迹。
- 代谢 tick：`balance < metabolic_rate` 饿死，否则 `balance -= metabolic_rate`（byte5=0 → 无代谢）。
- 衰变：`rng < R_DECAY` 死（R_DECAY=0 → 无）。
- 扩散 D=0 → keep=1.0，能量不动。
- 注入：R_INJECT/INJECT_UNIFORM/INJECT_TOTAL 全 0 → 无能量源。

# v4 核心改动（对三审）

1. 承认**类型=谱系驱动的发育状态**（非位置指定），删「非谱系/位置固有」；「由 byte6 决定」仅指类型集/K。
2. **能量模型全钉死**：种子能量 1.0、阈值 0.1、成本 0.1、代谢 0、子代能量 0、R_DECAY=0、μ=0、D=0、无注入、4 tick、GRID=7。
3. **K 是定值非区间**：断言 K(G_diff)=2、K(G_ko)=1（种子 4 次复制、子代能量 0 永不复制 → 5 格身体 = 种子 + 4×entry0）。
4. **主张=判据=K=2**；「4 类型」是枚举容量，由 differentiate 单元测试全 4 条目验证，不作仿真主张。
5. 检验③ 用「种子 4 子代自然落 n/s/e/w 四方向、全同型」作位置无关实证。
6. 撤销「非随机」主张（μ=0 确定 by construction）；byte7 锁 0。
7. **诚实边界：本实验 K=2 非 K=4**（子代能量 0 → 只触发 entry0）；K=4 级联是后续实验。

# 请判（prereg §5 四问）

1. A：4 细胞类型 + 功能差异=0 边界，作为第一实验自洽吗？
2. B：byte6 分化表 + byte7 锁 0，编码闭合吗？
3. C：「类型=谱系驱动的发育状态（非位置指定）」诚实定性成立吗？C4② 自相矛盾消除干净了吗？
4. D：能量模型钉死后三检验数字（K=2 vs 1、4/4 同型、9 断言）可操作、无「只写词没写数」了吗？「K=2 非 K=4」诚实边界成立吗？
5. 还有没有三审没抓到的、新的自相矛盾或过度声称？

VERDICT=
