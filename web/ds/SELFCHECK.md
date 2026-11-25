# SELFCHECK · 赛博生命体观测站（index.html）

> 交付：`index.html`（单文件，3492 行，含 CSS/JS）+ 本文件。
> 下面每条都指到代码位置（行号对应最终提交的 `index.html`）。行号会随任何改动漂移，函数名是稳定锚点。

---

## 0 · 我是怎么验的（不是"看着像就算"）

| 手段 | 做法 | 结果 |
|---|---|---|
| 语法 | 抽出 `<script>` 内容跑 `node --check` | 通过，0 报错 |
| 运行时（DOM/Canvas 全桩） | 在 Node 里用最小 DOM + Canvas2D 桩执行整份脚本，**真 rAF 语义**跑 900 帧；Canvas 每个方法都检查参数是不是 NaN/Inf | 0 异常、0 NaN；900 帧约 420 万次 ctx 调用（≈4.7k/帧） |
| 状态机 | 直接推 `tick()` 3000 次（=300s）+ 1000 次 | 见 §2 末尾的实测分布 |
| 交互 | Node 里 `toggleEdge('E6')` 后连推 80 tick，比对 `err` | 0.042 → 0.062（+0.020），断边确实抬高误差 |
| 视觉 | Edge headless 截图 1600×1000 / 1280×900 / 820×900 | 三档布局都成立（见 §1 第 16 条） |
| 断边/抽屉 | 用临时 `location.hash` 钩子截图确认后**已删除**钩子 | 断边为虚线+灰+裂口+Δerr；抽屉 440px 覆盖层，含打字机 |

> 注：headless 的虚时间会把 `performance.now()` 停住，所以截图只能反映**开局帧**；动画与数值推进是用 §0 第 2、3 条在 Node 里验的。

---

## 1 · 验收清单 1–16

| # | 项 | 实现位置 | 判定依据（可以直接照着查） | 自评 |
|---|---|---|---|---|
| **1** | 单文件零依赖 | 全文；唯一样式块 7–331，唯一脚本块 473–3490 | `grep` 结果：`https://` **0**、`<script src=` **0**、`import ` **0**、`setInterval` **0**；字体只用系统栈 `--sans / --mono`（`CSS :root`）；颗粒噪点是运行期 `canvas.toDataURL()` 生成的内联 data URI（`makeGrain` 3451），不是外链图片 | 100% |
| **2** | 角色 | `updatePose` 1295 · `drawCharacter` 1331 · 17 个 `draw*` 子函数 1386–1950 | **14 条锚点**：①呆毛 `drawAhoge` 1876（`POSE.ahoge` 3.1s 相位摆动）②蕾丝头饰带 `drawHeadband` 1811（11 齿 + 蕾丝孔）③双侧蝴蝶结 `drawBows` 1844 ④深蓝长波浪发 `drawBackHair` 1386 ⑤大圆蓝瞳 `drawEye` 1688（上缘 #5B9BD5→下缘 #C6E8F5、两颗大小不一高光、下缘反光弧）⑥腮红 `drawFace` 1646（透明度 0.25↔0.75 随 arousal）⑦白立领+金属扣 `drawTorso` 1508 ⑧藏青胸衣 3 颗小圆扣 同函数 ⑨白泡泡袖 `drawArms` 1537 ⑩白围裙+蓝鲸 `drawApron` 1570（鲸有喷水）⑪两层裙 `drawTopSkirt`/`drawLaceSkirt` ⑫左后鲸尾 `drawTail` 1919（3 节骨链，末端延迟 0.42rad≈120ms）⑬黑皮鞋 `drawLegs` 1431 ⑭1px 深色描边 `strokeInk` 1327（每个形状 fill 后 stroke #0C1A2A）。**呼吸 4s**：`POSE.breath=1+0.015·sin(2πt/4)`，作用于躯干 group（1348 的 `scale(1, p.breath)`）；**眨眼 6–9s**：`updatePose` 1308–1316，`open` 双帧 0.05/0.62，闭合 80ms | 82%<br>（形状对，但是矢量简化，没有参考图的厚涂质感） |
| **3** | 生命舱 | `drawCapsule` 1168 · `rebuildBg` 1059 · `drawNebula` 1110 · `MOTES` 660 | 尺寸常量 `CW=480, CH=520`（1019 行定义，画在 `L.capX/capY`）；**双层描边**外 1px 冰青 40%+内 1px 白 8% 间隔 6px（1245–1251）；**上半深空 / 下半海床 / 中间水面线**：bgCache 两层渐变（1059–1078）+ 水面线 2px @18% 随呼吸 ±1px（1200–1214）；**60 个浮游微粒自下而上**（`MOTES`，1225–1237，`m.y -= v`）；40 条海床刻痕（1096–1105）；**边缘辉光 4s**：`0.10+0.08·(0.5+0.5sin(2πt/4))` + F 突降加成（1169–1181）；四角 20px 取景标记 1253–1260；HUD 三处：`F x.xxxx`（1266）、24×24 情绪罗盘带 5s 尾迹 `drawCompass` 1263、底部名字+状态词 | 95% |
| **4** | 内环六件套 7 边 | `EDGES` 576 · `NODES` 590 · `drawInner` 2008 · `edgeStrength` 2145 | 6 节点（感知/记忆/预测/情绪/决策/代谢）围环；**7 条边**字段名与后端 `edges.*` 一一对应：`energy_to_resolution / energy_to_depth / energy_to_exploration / error_to_arousal / arousal_to_temperature / memory_to_prediction / valence_to_decision`；每条边 1px 冰青 46% 曲线 + **1–3 个粒子沿方向流动**，流速 `0.10+0.55·edgeStrength(e)` 绑到该边真实调制量（E1=1−energy/1.6，E4=arousal，E6=记忆占用…） | 95% |
| **5** | 边级消融可交互 | `toggleEdge` 993 · `drawInner` 切断分支 2032–2098 · `hitEdge` 3269 · `buildAblate` 970 | 切断后同时发生 5 件事：①`setLineDash([3,5])` ②色降到 `rgba(126,155,181,.36)` ③粒子**停在原地**并变冷灰 ④环上跳过中点 ±4.5% 路径 → **张开裂口**，裂口两端画琥珀断口点 ⑤中点开关由实心变空心。**3 秒后**浮现 `Δerr +0.0xx`（2113–2121）。左栏 7 个开关与环上开关共用同一份 `EDGES[i].on`（`syncAblate` 986）。点击命中：`hitEdge` 14px 容差，中点开关 12px 优先。任意一条可切可恢复（`全部复位` 按钮 + 再点一次） | 95% |
| **6** | 中环 P0–P6 | `ARCS` 600 · `drawMid` 2159 | 7 段 ×51.4°，段间 4°；语义各不相同：P0 `search`（弧外搜索状游走→找到内塌）、P1 `parallel`（两条并行流，**间距=err×90px**）、P2 `converge`（收束成越来越细一束 + 弧厚随压缩比）、P3 `split`（子段数随运行 3–7 变化、亮度不均）、P4 `pulse`（周期脉冲从一端扫到另一端）、P5 `shift`（`rewriteT` 时整体位移一格 + `semantic`/`gradient` 两个诱饵点，被咬时亮珊瑚红并弹开）、**P6 `sealed`**：13px `#7E9BB5@13%` 灰带 + 斜纹 + 7 个越来越暗的遗忘残留点 + 1.4px 琥珀封条 + 斜纹 + `SEALED` 字样 + ⊘ descope 徽章（2313–2360） | 90%<br>（P3 的"专家数"是动画变量，不是真实专家数） |
| **7** | 外环 VFE | `drawOuter` 2335 | **4 条等值线**（半径 1.155–1.329×r1，72 点采样 + 双频 wobble 缓慢形变；`fDropT>0` 时整体内收 3.5% 再回弹）；**F 拆两根辐条**：左 `accuracy` 青、右 `complexity` 琥珀，长度按 `a/(a+c) : c/(a+c)` 分配 92px，**两根之和 = F**（因 `S.F = a + c` 由同一帧写死）；外侧菱形 **κ 桥** + `E xx.x J` 焦耳弧（两本账不混）+ 36 个刻度 90s 自转 | 90% |
| **8** | 岩芯柱 | `CORE` 611 · `drawCore` 2415 | 56×420 竖柱，五段**自下而上**：基座（横向能量曲线刻痕）/ 预测-代谢（5 个 σ 钟形，宽度随 tick 抖）/ VFE（青琥珀细条纹交替）/ VFE 生态（正弦 θ₀ + 46 个噪点）/ 六件套（环状纹理 + 7 个缺口位，缺口位对应该边是否被切）。**能量=认知深度计**：`litUpTo = starving ? 2 : max(2, round(eN·5))`（2424），未亮层 alpha 0.13；2px 琥珀游标在层间缓慢上下；柱底 `26 TESTS / GREEN`；顶部 `L n/5` 或 `BASE ONLY` | 95% |
| **9** | 星图框 340×340 | `drawMap` 2689 · `seedLineage` 627 · `starPos` 2875 | CSS `#starmap{width:340px;height:340px}`；边框 **24 刻度**（四根长的）+ 四角 `ρ σ g t`；族谱层：位置 = `genome_hash → hash32 → mulberry32(hash)` 派生（**同一个基因组永远同一位置**）、大小=代数、亮度=`log(balance)` 归一、色相=lineage 6 种冷色、parent 连线 0.5px 只连三代、**精英金环** `#F0B860@40%`、**被淘汰 `alive=false` → 亮度 0.08 且不再闪**（2818–2826，"死亡不是删除是变暗"）、当前个体 22px 双缺口环缓慢转。框底 `LINEAGE 7 · GEN 1,284` + `ELITE 3`。交互：悬停出 `ID·GEN·bal·0xhash`、滚轮缩族谱、点星云暂停、双击 `.big` 放大到 520 观感 | 90% |
| **10** | 星云 + 疑惑三级 | `drawNebula` 1110 · `NEB`/`lightNebulaStar` 2662 · `collapseNebula` 2667 · `nebulaCollapsed` 2672 · `drawDoubtMap` 2879 · `drawDoubtEcho` 1139 | 思考态（`D>0.72` 或 P5 改写或对话中）时：族谱降到 **15% 并缩到 0.94**，星云涌出 3 条主旋臂 + 1 条可变旋臂，**角速度 = tokenRate**（`S.tokenRate` 由 D 与 sin 合成），旋臂根部标 `P1/⑨/P5`，持续点亮新星（2s 内 0→100%→60%）；思考结束 `collapseNebula` → 400ms 收束 → `nebulaCollapsed` 把新星**落进族谱**（parent = 当前个体，gen+1）。**疑惑**：`D` 分级 → `fog`（5 层无结构暗蓝雾）/ `ring`（缺口 40°、8s 一圈、缺口两端断点）/ `vortex`（暗心 + 5 条亮边吸积盘 + 星云转速 30%/亮度 60%）；解决瞬间 `doubtResolve` 闭环 + 闪 + 外扩涟漪（2921–2928），同时 `S.blinkForced` 让她瞳孔放大并眨眼、呆毛弹一下 | 90% |
| **11** | 左右栏胶囊 | HTML 357–450（左①⑦⑨⑤ / 右②④⑫σ）· `pillSpec` 889 · `renderPills` 937 · `drawSpark` 903 | 8 个 pill（大 220×64 / 小 168×44，圆角=高/2，`backdrop-filter:blur(20px)`，1px 冰青 16%）；每个：24×24 线性图标 + 中文 13px + 英文 9px 大写 0.12em + **等宽动态数值**（每 tick 取真实状态）+ **2px 火花线 60 点/最近 60s** + **顶部 1px 状态光带**（颜色跟健康度：绿/蓝/琥珀/珊瑚）+ 旧值 300ms 尾迹（`.ghost`）+ 诚实徽章 + `d=…` 小字。① 的图标是**随 T 转的温度旋钮**（`setAttribute('rotate')`），⑨ 的图标是**2×2 情绪矩阵，当前格亮**（对象×价符号，939–951）。Hover 上浮 2px + 30° 高光掠一次 | 88%<br>（②有损编码带 / ④记忆 40 槽 / σ 双钟形叠加未做，见 §3） |
| **12** | L 带 | `drawLBand` 2951 | 92px 四格（比页面再暗一档，竖线只在上下 12px 处画）：L1 身份 = **永不抖动的同心圆**（全页唯一静止物）+ `genome_hash ab12cd`；L2 = **hash 链 6 节**，每节 `prev_hash → hash` 前 3 位（真用 `hash32` 串起来）+ `Σincome ≤ world_mint` + `AUDIT ✓` 印章；L3 = 方形每 8s 分裂成两个（`(t%8)/8` 归一化，子代标 `a1` + parent hash）；L4 = 5 根高低不等的竖条，最高有琥珀顶光，**被淘汰的条变暗不消失**。**L5 悬在带上方的虚线河流**：`dash 4 6`、琥珀 60% → 冰青 10% 渐变、**自身带一个缺口**（半开环）+ 缺口两端小点 + 5 条细线垂进 L1–L4 + `intent → teleonomy` 标注 + 4 颗水滴流速 = 降级率 | 92% |
| **13** | 底部抽屉 | HTML 455–470 · `herSay/meSay` 3139/3146 · `makeThought` 3155 · `stepStream` 3188 · `drawArcFlash` 3239 | 把手 40px（`▲ 内省流`，hover 上浮 4px 并显示"上次对话 3 分钟前"），拉起 440px / 500ms / `cubic-bezier(0.22,1,0.36,1)`；左 55% 对话：她的消息**无气泡**，左侧 2px 生物蓝竖线 + 内缩 16px，你的消息右对齐灰蓝无背景；右 45% 内省流：**逐字打字机**，速度由 VFE 驱动（`trend = F[59]−F[50]`，F 降 46cps / F 升 16cps / 疑惑 ×0.5 且插 `……` 停顿），每 3 段落插一个 `[P1 预测耦合]` 标签且**环上对应弧同步亮一次**（`drawArcFlash`）；顶部叠加实时 VFE 曲线；思考时左上 8px 小图标旋转；输入框只有一条 1px 底线 | 93% |
| **14** | 诚实徽章四形状 | `badgeSVG` 919 · `BADGE/BADGE_NUM` 957 | 实心圆 `#7FE0B0`=闭环 / **缺口的圆**（`stroke-dasharray 3.77 1.26` 挖出 60°）`#F0B860`=半开环 / 圆+横杠 `#7E9BB5`=descope / 空心方 `#E8705A`=未达成。四种都用（⑦✅ ⑤⏳ ④🚫 σ⏳ P6⊘），旁边永远跟 `d=.81 / 20 sd / d=−1.0 / MISCAL` 这类小字。"缺口的圆"贯彻到全站：L5 垂落曲线、P6、④记忆胶囊都是同一个形状语言 | 100% |
| **15** | 性能：一个 rAF | `frame` 3414 | 全站只有 `requestAnimationFrame`：`boot` 里 `requestAnimationFrame(frame)` 一次，`frame` 末尾自我续帧（全文 rAF 出现 2 次，都是同一个循环）。`setInterval` **0** 次；`tick()` 由帧内累加器 `accT += dt; while(accT>=100) tick()` 驱动（3423–3425），draw 里不 new 大对象：浮游微粒/星点/边粒子/噪声点全部在初始化时一次分配（`MOTES` 660、`NEB`、`EDGES[i].p`），星点光晕改用 6 张预生成精灵 `drawImage`（`GLOW` 2637）而不是逐帧 `createRadialGradient`。900 帧桩测 ≈4.7k ctx 调用/帧 | 90% |
| **16** | 响应式 | CSS 304–327 | `<1360px`：左右栏收成两条**横向胶囊带**（`#main` 变单列、pill 变 168×44 横排、星图与消融台隐藏）；`<860px`：`#left/#right{display:none}`，`#main{display:block}` + `#center{position:absolute;inset:0}`，只留**舱体 + 岩芯柱 + L 带**（截图 820×900 已验证）；`prefers-reduced-motion` 关掉过渡 | 92% |

---

## 2 · tick 状态模型（没有后端，全部本地生成）

### 2.1 时钟与调用顺序

```
frame(now)                                    // 唯一的 rAF
  dt = min(80, now - last)                    // 切标签页回来不补太多
  accT += dt; while (accT >= 100) { tick(); pushCtrl(); accT -= 100; }   // 100ms 一步
  updatePose(t)  stepExpression(dt)  stepStream(dt)
  drawStage / drawMap / drawLBand / renderPills / drawFCurve / drawTop   // 全部只读状态
```

`tick()` 687–845 是唯一的写状态入口，顺序即因果顺序，每一步读到的都是上一步的结果。

### 2.2 状态量（550–575，字段名对齐 SPEC 附录 A）

`energy / valence / arousal / resolution_noise / horizon / explore / temp / bias /
err / errRef / D / F / accuracy / complexity / Ej / kappa / mu / sigma / sigmaStar /
memory / salience / decay / epistemic / maxErr / rho / s / c / K / rwD / gen / activeLayer /
starving / doubtShape / thinking / tokenRate`

外部可写开关：`EDGES[i].on`（7 个）、`DRAIN`（点岩芯柱强制抽能）、`S.chatThink`（对话触发思考态）。

### 2.3 因果链（与 SPEC §0 的 5 条修正一一对应）

```
① 能量（认知资源，不是血量）
   cyc    = 0.5+0.5·sin(T·0.0748 + 1.12)            // 周期 84s
   eTgt   = max(0, 1.62·cyc^0.75 − 0.12)            // 谷底真的到 0
   energy += (eTgt − energy)·0.09 + nz·0.007        // 一阶跟随，不跳变
   eN     = clamp(energy/1.30, 0, 1)
   starving = energy <= 0.001

② 一条能量分发到 4 个旋钮（E1/E2/E3）
   resolution_noise = E1 ? 0.040+0.20(1−eN) : 0.50   // 断了 → 噪声 0.05→0.5
   horizon          = E2 ? round(1+5eN) : 1          // 断了 → 只剩 Markov 1 步
   explore          = E3 ? 0.020+0.34·eN·epistemic : 0.020
   starving 时三个旋钮直接钉死（0.5 / 1 / 0.02）

③ 预测误差（分布，不是标量）
   burst  = 0.55 + 2.30·max(0, sin(T·0.22 − 1.5))^5  // 大部分时候安静，偶尔被惊到
   errTgt = (0.008 + 0.23·noise + 0.014(6−h)/5 + 0.24·|σ−σ*|
             + (E6?0:0.055) + (E2?0:0.024)) · burst
   err    = lerp(err, min(errTgt,0.26)+nz·0.004, 0.16)
   σ      → σ*（σ* = 0.185+0.035·sin(0.043T)）       // 校准：太窄=追靶，σ=σ* 才是校准

④ 相对意外 D（这是"疑惑"的唯一来源）
   errRef = max(0.045, median(err 最近 60 tick))     // 0.045 是下限
   D      = tanh(err / errRef)
   → D<0.5 无 / 0.5–0.75 雾 / 0.75–0.90 未闭合的环 / >0.90 暗涡

⑤ 唤醒与温度（E4/E5）
   arousal = E4 ? 0.14+0.74·D+0.10·|v| : 低幅漂移
   temp    = E5 ? 0.05·(1+0.62a−0.35·max(0,−v)) : 0.05
   bias    = E7 ? 0.1·v : 0

⑥ VFE 两本账
   accuracy   = clamp(0.006 + 0.45·err²/σ², .003, .14)          // 心：预测准
   complexity = clamp(0.006 + 0.011·(μ²+0.012)/σ² + 0.0007(6−h), .003, .14)  // 身：偏离先验
   F = accuracy + complexity                                     // 两根辐条长度和 = F
   Ej = 9.4 + 28·F                                               // κ 桥：nat → 焦耳，分账
```

**7 条边被切断后的可观测后果**（都有数值，不是装饰）：

| 边 | 切掉之后 |
|---|---|
| E1 能量→分辨率 | `noise` 钉死 0.5 → `err` 上台阶、她的脸/眼高光变钝（fid 掉到 0.18） |
| E2 能量→视界 | `horizon=1`（只剩一步）→ `err` +0.024 项 + 岩芯柱 VFE 层变薄 |
| E3 能量→探索 | `explore` 钉 0.02（变贪婪）→ 好奇胶囊与 L5 河流流速同时掉 |
| E4 误差→唤醒 | `arousal` 不再被 D 拉起来 → 温度、腮红、瞳孔环转速全都平掉 |
| E5 唤醒→温度 | `temp` 钉 0.05 → ① 旋钮不再转，情绪不再影响发散度 |
| E6 记忆→预测 | `err` +0.055 项（实测 0.042→0.062）→ 星图更容易进入思考态 |
| E7 效价→决策 | `bias=0` → 心情不再影响下注 |

其他推进：记忆条目 + 概率/秒（`salience`、`decay`）、每 3.4–6s 一次自我改写（`K+`、P5 段位移一格、她抖一下、眨眼）、`activeLayer = starving?1:ceil(eN·5)`、状态词（饥饿/疑惑/整合中/降级中/观察中，紧急态即时切，其余 20–60s 换）、族谱随机淘汰一个非精英（变暗到 8%）。

### 2.4 实测分布（Node 里推 3000 tick = 300s）

```
D 四档占比：  无 44%   雾 38%   未闭合的环 10%   暗涡 8%
D min/med/max：0.19 / 0.54 / 1.00
能量：300s 内 2 次触底（各 5–7s 为 0），"低能量"占约 27%
F：常态 0.02–0.06，饥饿+受惊时到 0.2 上下；F ≡ accuracy + complexity（严格相等）
断 E6：err 0.042 → 0.062
```

> 为什么给 `errRef` 加 0.045 下限：`tanh(err/median(err))` 在平稳信号上恒等于 `tanh(1)≈0.76`，疑惑会永远亮着。加下限 + 给 `err` 加 `burst` 之后，D 才真的在四档之间走（上表）。这是对 SPEC 公式的一处工程修正，写在这里而不是藏着。

---

## 3 · 与规格的偏差（诚实清单，对应页面上那套徽章语言）

| 项 | 规格 | 我做的 | 为什么 | 徽章 |
|---|---|---|---|---|
| 三环半径 | 固定 320/400/480 | `ry1 = clamp(0.80·可用高度, 262, 336)`，`rx1 = 1.08·ry1`，比例保留 **1 : 1.15 : 1.29**（`computeLayout` 1023） | 480×520 舱体 + 300/320 侧栏之后，半径 480 的圆会糊到栏外；等比收敛后三环仍互不相交、仍能绕开舱体 | ⏳ 半开环 |
| 代码规模 | 1200–2500 行 | **3492 行** | 16 项全做 + 角色 17 个绘制子函数 + 逐行中文注释；没有为凑行数灌水，也没有为压行数把功能删掉 | ⏳ |
| §9.1 格内插图 | 温度旋钮 / 有损编码带 / 2×2 矩阵 / 0–1 刻度条 | 只做了 ① 旋钮（指针随 T 转）和 ⑨ 2×2 矩阵（当前格亮），其余用「图标 + 等宽数值 + 火花线 + 光带」表达 | 验收第 11 条只要求数值+火花线+光带，已满足；再做 4 套格内插图会把胶囊撑破 | 🚫 descope |
| 对照台 5 组 | 5 套真实 ABM 复现 | 5 条曲线共用同一 `err` 按倍率缩放（`drawStrip` 2556） | 没有后端，本地只跑一套状态机；倍率是常量，不假装是实验数据 | 🚫 descope |
| P3 专项化 | 专家数=子段数 | 子段数 3–7 随运行变化，但背后没有真实专家池 | 同上 | ⏳ |
| 星图基因组 | 真 `genome_hash` 解码 | `hash32(genome) → mulberry32` 派生位置/谱系/balance | 没有真基因组，但**确定性**这一条严格遵守 | ⏳ |
| P5 → ⑫ 琥珀细线 | 事件表里的一条 | 只做了 P5 段位移 + 她抖一下 + 眨眼，没画那条线 | 时间；不影响任何验收项 | ✖ 未达成 |
| 记忆召回的细线 | ④ 的点闪 + 细线连到舱体 | 用一圈涟漪代替 | 同上 | ✖ 未达成 |
| 三环 90s 自转的"刻度" | F/accuracy/complexity 三个刻度 | 36 个刻度在转，三个量做成两根辐条 + 中心 `F x.xxxx` | 视觉上读数更直接 | ✅ |

---

## 4 · 一句话总结

页面打开就是：她在呼吸（4s）、环在转（40–90s）、数字在跳（100ms tick、800ms 插值）；
点环上任意一条耦合边 → 那条边变虚线发灰、粒子停住、**环上张开一个裂口**、3 秒后浮出 `Δerr`，
她的 `err` 当场抬高、岩芯柱退层、状态词变成"降级中"。再点一次，闭环合上。

DONE
