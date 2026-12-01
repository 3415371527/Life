你是对抗评审（第二路）。只审 Stage 0 预注册 v1.2 是否修掉你 v1.1 FAIL 的四条承重（K1 基板不可逐字实现、K2 ε 不可赢、K3 pilot 可挑点、K4 oracle 对比错配）。不放水。末行 `VERDICT=PASS/FAIL`。

v1.2 已改 `docs/PREREGISTRATION-③-Stage0-预测行动代谢.md`。逐条：

## K1 基板
- truth table：has_r1/has_r2；初始棋盘 alive 均 (true,true)，p=3,r=0；突变 0.005 翻一型；消费 (true,true)→各 0.5u；(true,false)→p1+=u；(false,true)→p2+=u；(false,false)→死。v1.1 的「各 0.5u」只对双型。
- 死亡/新生清零 r=p=0；死格不接收 F（r+=g_in·F 只对 alive）；复制落点 左→右→上→下 第一个 dead；无则不复制作。
- F=G·D；G=exp(−d²/(2σ²))；D 逐格消耗图（初始 1，捕获 ×0.7，每 tick 回涨 1%）；中心浮点移动、循环边界、无插值。
- 唯一时序：① 算 F_t；② forager 用 t−1 末 P+E+上一动作+cue_t；③ 移动/成本/捕获/`D*=0.7`；④ 组织 tick 用 **F_t（消耗前）**；⑤ 中心移动/D 回涨/记录。捕获只影响 t+1。

## K2 判决
- 主指标 = 每 episode 平均净能量（无封顶）；生存时间次（episode 300）。
- ε=max(0.10×|best-control train 均值|, **0.05**)；Step2 ε=max(0.10×|S1 train 均值|,0.05)。
- n=12：train 601–612，test 501–512；配对置换最小 p≈0.00049；配对 t 另报。
- 可行性门（train）：best-control 均值>0 且 oracle>best-control+ε；否则 Stage 0 作废。

## K3 pilot
- 固定 c_maint=0.0005；9 点网格 c_move{0.001,0.002,0.004}×c_cap{0.01,0.02,0.04}；pilot 9–13（5 seeds）。
- 字典序（c_move升、c_cap升）取第一个满足：随机中位生存∈[125,175]（300 tick 的 42–58%）；oracle 生存=300；oracle 净能量>贪心+20%。全不满足⇒作废，不调网格。
- 选中点冻结；pilot 只校准不判决。

## K4 oracle/可赢性
- 斑块 |v|=1.2（>forager 1.0），σ=2.0，Δ=20（24 格领先），cue=v+N(0,0.5²)。
- oracle=未来场 5 步 lookahead 规划器（知道 G(t..t+Δ) 与 D 演化，枚举 5 步，期望捕获最大，同成本）；不是追几何中心。
- 贪心=5×5 当前 F；cue-AR1=cue 20 阶 AR→速度→沿其移动；同维线性/随机重连/统计场/shuffle/阈值关断如前。
- 可赢性门 oracle>贪心+20%（pilot 9–13）；pilot 同时报捕获差与侵蚀占比，证明门测预测而非侵蚀。

## 其他
- 进化：pop16、20 代、elite2、tournament3、3 episodes×300 tick；pilot 计时检查，超预算作废。
- 反炼狱：冻结世界/任务/观测/动作/基板/架构/种子/超参；每格一次；B5 新格 train 621–632/test 521–532，自带 S1/S2，只跑一次。

请只审：
1. K1 是否已逐字可执行、无隐含歧义（尤其 F_t 消耗前/死格不接收/复制落点/类型 truth table）？
2. K2 净能量+ε 地板+n=12+可行性门是否解决不可赢？Step2 ε 参照是否够？
3. K3 9 点网格+字典序第一+5 pilot 是否堵住挑点？pilot 只校准是否成立？
4. K4 oracle lookahead+速度 1.2/1.0+σ=2 是否让 20% 门测预测而非侵蚀？是否仍有刀刃/假阴性？
5. 预算 pop16/20代/3×300 是否可行？突变负荷不等（C2 341 符号 vs 线性 140）是否需处理？
6. 还有承重阻塞吗？若 PASS，第一条实现做什么；若 FAIL，只列承重阻塞。

逐条结论 + 承重杀线，末行 VERDICT。
