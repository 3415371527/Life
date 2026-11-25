// AYANE 的 Minecraft 身体
// mineflayer bot 连本地 vanilla 1.20.1 服务器，把她的需求（饿/渴/冷）映射成
// 真实 Minecraft 动作（吃真食物、靠近水、夜里找光），情绪从真实处境实时算。
// 状态落盘到 web/minecraft/state.json（观测站页面轮询）+ her-state.json（需求续命）。

'use strict';

const fs = require('fs');
const path = require('path');
const mineflayer = require('mineflayer');
const { pathfinder, Movements, goals } = require('mineflayer-pathfinder');
const Vec3 = require('vec3');

const PASSIVE_MOBS = new Set(['pig', 'cow', 'sheep', 'chicken', 'rabbit', 'cod', 'salmon', 'tropical_fish', 'mooshroom', 'horse', 'donkey', 'mule', 'turtle', 'panda', 'fox', 'bee', 'goat', 'axolotl', 'frog']);
const HOSTILE_MOBS = new Set(['zombie', 'skeleton', 'spider', 'creeper', 'witch', 'zombified_piglin', 'drowned', 'husk', 'stray', 'slime', 'phantom', 'enderman', 'cave_spider']);

const HOST = '127.0.0.1';
const PORT = 25565;
const NAME = 'AYANE';
const VIEWER_PORT = 3007;

const WEB_STATE = 'D:/game/game/Life/web/minecraft/state.json';
const SAVE_STATE = path.join(__dirname, 'her-state.json');

// ---------------- 需求/情绪模型（从 2D sim 语义迁移到 Minecraft 身体） ----------------
// hunger 0..1、thirst 0..1、cold 0..1；情绪 valence/arousal/fear/curiosity。
const Needs = {
  hunger: 0.3,
  thirst: 0.3,
  cold: 0.2,
  valence: 0.0,
  arousal: 0.2,
  fear: 0.0,
  curiosity: 0.3,
  eatCount: 0,
  drinkCount: 0,
  survivedTicks: 0,
  lastText: '',
  actions: [],      // 实况动作日志（本次会话，落盘到 state.json 给观测站页面轮询）
  activity: '',     // 当前活动（连续状态去重 + 实况流「当前」标签）
  activityKind: '', // 当前活动类别（逃命/进食/饮水/猎食/捡拾/守夜/移动）

  load() {
    try {
      const j = JSON.parse(fs.readFileSync(SAVE_STATE, 'utf8'));
      Object.assign(this, j);
      console.log('[AYANE] 需求从存档续命：', JSON.stringify({ hunger: this.hunger, thirst: this.thirst, cold: this.cold, eatCount: this.eatCount }));
    } catch (e) { /* 首次启动无存档 */ }
  },
  save() {
    try {
      fs.writeFileSync(SAVE_STATE, JSON.stringify({
        hunger: this.hunger, thirst: this.thirst, cold: this.cold,
        valence: this.valence, arousal: this.arousal, fear: this.fear, curiosity: this.curiosity,
        eatCount: this.eatCount, drinkCount: this.drinkCount, survivedTicks: this.survivedTicks,
      }, null, 2));
    } catch (e) {}
  },
  tick() {
    this.hunger = Math.min(1, this.hunger + 0.0016);   // 慢慢变饿
    this.thirst = Math.min(1, this.thirst + 0.0012);   // 慢慢变渴
    // 冷：夜里/泡水变冷，白天/近光回暖（在 update() 里结合世界状态再调）
  },
};

// ---------------- bot 创建 ----------------
const bot = mineflayer.createBot({
  host: HOST,
  port: PORT,
  username: NAME,
  auth: 'offline',
  // 别让默认的自动装备/看地板干扰她
  version: '1.20.1',
});

Needs.load();

let mcData = null;

// 求生记忆：记住「有资源的位置」，饿到绝望时回去，不再盲目游荡饿死。
const survivalMemory = {
  lastGood: null,       // 最近一次「吃到/砍到」的位置
  goodSpots: [],        // 记住的资源点（最多 12 个）
};
function rememberGoodSpot() {
  if (!bot.entity) return;
  const p = bot.entity.position;
  const spot = { x: Math.floor(p.x), z: Math.floor(p.z) };
  survivalMemory.lastGood = spot;
  if (!survivalMemory.goodSpots.some(s => s.x === spot.x && s.z === spot.z)) {
    survivalMemory.goodSpots.push(spot);
    if (survivalMemory.goodSpots.length > 12) survivalMemory.goodSpots.shift();
  }
}

// 死亡自动重生：死了 2 秒后重生，不再停在原地。
bot.on('death', () => {
  console.log('[AYANE] 死了，2 秒后重生');
  setTimeout(() => {
    try { bot._client.write('client_command', { payload: 0 }); } catch (e) {}
  }, 2000);
});

// 30 秒连不上服务器就退出，交给启动器守护循环重启（服务器晚起也能最终连上）
const spawnTimeout = setTimeout(() => {
  if (!bot.entity) {
    console.log('[AYANE] 30 秒内没连上服务器，退出等守护重启');
    process.exit(1);
  }
}, 30000);
bot.once('spawn', () => clearTimeout(spawnTimeout));

bot.once('spawn', () => {
  mcData = require('minecraft-data')(bot.version);
  bot.loadPlugin(pathfinder);
  const defaultMove = new Movements(bot, mcData);
  defaultMove.canDig = false;       // 先不挖方块，专注生存
  defaultMove.allow1by1towers = false;
  bot.pathfinder.setMovements(defaultMove);
  console.log('[AYANE] 已出生。世界：', bot.game.dimension, '位置：', bot.entity.position);

  // 本地控制通道（解耦：不用网页 viewer，改用本地程序接入控制）。
  startControlServer();
});

bot.on('error', (e) => {
  console.log('[AYANE] bot error:', e.message);
});

// 断线/被踢 → 退出，由启动器守护循环自动拉起，重新连服务器（位置/背包/血量由服务器存档续上）
bot.on('kicked', (reason) => {
  console.log('[AYANE] 被踢出：', JSON.stringify(reason));
  process.exit(0);
});

bot.on('end', () => {
  console.log('[AYANE] 连接断开');
  process.exit(0);
});

// ---------------- 工具 ----------------
function isWater(pos) {
  if (!mcData) return false;
  try {
    const b = bot.blockAt(pos);
    return b && b.name === 'water';
  } catch (e) { return false; }
}

function isLava(pos) {
  if (!mcData) return false;
  try {
    const b = bot.blockAt(pos);
    return b && b.name === 'lava';
  } catch (e) { return false; }
}

// 最近的敌对怪物（生存威胁）
function nearestHostile(maxDist) {
  let best = null;
  for (const id in bot.entities) {
    const e = bot.entities[id];
    if (!e || e === bot.entity) continue;
    if (e.type === 'mob' && HOSTILE_MOBS.has(e.name)) {
      const d = e.position.distanceTo(bot.entity.position);
      if (d < maxDist && (!best || d < best.dist)) best = { entity: e, dist: d };
    }
  }
  return best;
}

// 逃离某个实体：往反方向跑
async function flee(from) {
  bot.setControlState('sprint', true); // 疾步逃跑
  const me = bot.entity.position;
  const away = me.minus(from.position).normalize();
  const target = me.plus(away.scaled(18));
  try {
    // GoalNearXZ 只约束 XZ、Y 交给寻路——避免 Y 不可达导致原地打转。
    await bot.pathfinder.goto(new goals.GoalNearXZ(target.x, target.z, 1), 2500);
    bot.setControlState('sprint', false);
    return true;
  } catch (e) {
    bot.setControlState('sprint', false);
    return false;
  }
}

// 战斗：攻击 + 拉扯（边打边退，拉开距离减少挨打）+ 疾步。有弓且 mob 远 → 远程先射。血低时调用方应改走 flee。
async function fight(mob) {
  setActivity('fight', '战斗：' + (mob.name || mob.username || '怪'));
  bot.setControlState('sprint', true);
  let hits = 0;
  try {
    // 有弓且 mob 距离 > 5 → 先远程射两箭。
    const hasBow = bot.inventory.items().some(i => i.name === 'bow');
    const dist = bot.entity.position.distanceTo(mob.position);
    if (hasBow && dist > 5) {
      for (let s = 0; s < 2; s++) {
        if (mob.isValid === false) break;
        await shootBow(mob);
        await sleep(300);
      }
    }
    while (hits < 12 && bot.health > 6 && mob.isValid !== false) {
      // 面向并攻击。
      await bot.lookAt(mob.position.offset(0, mob.height || 1, 0));
      bot.attack(mob);
      hits++;
      // 拉扯：往远离 mob 的方向退 2 格，拉开距离。
      const me = bot.entity.position;
      const away = me.minus(mob.position).normalize();
      const back = me.plus(away.scaled(2));
      try { await bot.pathfinder.goto(new goals.GoalNearXZ(back.x, back.z, 1)); } catch (e) {}
      await sleep(250);
    }
  } catch (e) {}
  bot.setControlState('sprint', false);
  return hits > 0;
}

// 附近的被动动物（食物来源）
function nearbyAnimals(maxDist) {
  const out = [];
  for (const id in bot.entities) {
    const e = bot.entities[id];
    if (!e || e === bot.entity) continue;
    if (e.type === 'mob' && PASSIVE_MOBS.has(e.name)) {
      const d = e.position.distanceTo(bot.entity.position);
      if (d < maxDist) out.push({ entity: e, dist: d });
    }
  }
  out.sort((a, b) => a.dist - b.dist);
  return out;
}

// 附近掉落在地上的可食物品
function nearbyFoodItems(maxDist) {
  const out = [];
  for (const id in bot.entities) {
    const e = bot.entities[id];
    if (!e) continue;
    if (e.name === 'item' && e.metadata) {
      // item 实体：读其物品名判断能不能吃
      try {
        const itemId = e.metadata.find(m => m.key === 'itemstack_id')?.value;
        // 简化：靠近后自动捡起，捡起后再判断
        const d = e.position.distanceTo(bot.entity.position);
        if (d < maxDist) out.push({ entity: e, dist: d });
      } catch (err) {}
    }
  }
  out.sort((a, b) => a.dist - b.dist);
  return out;
}

// 背包里能吃的
function findEdible() {
  const foods = bot.foods || [];
  if (!foods.length) return null;
  // 优先吃恢复多的（foodPoints 高）
  const mcFoods = mcData ? mcData.foodsArray : null;
  const item = bot.inventory.items().find(it => {
    if (mcFoods) return mcFoods.some(f => f.id === it.type);
    return foods.some(f => f.name === it.name);
  });
  return item || null;
}

async function eat(item) {
  try {
    await bot.equip(item, 'hand');
    await bot.consume();
    Needs.eatCount += 1;
    Needs.hunger = Math.max(0, Needs.hunger - 0.7);
    // 效价（情绪）由 Rust 情感反射出，JS 不在此写。
    logEvent('eat', '吃了一口 ' + (item.name || '食物'));
    console.log('[AYANE] 吃了', item.name, 'food=', bot.food);
    return true;
  } catch (e) {
    console.log('[AYANE] 吃失败', e.message);
    return false;
  }
}

async function hunt(mob) {
  const { entity } = mob;
  logEvent('hunt', '去猎食 ' + (entity.name || entity.mobType));
  console.log('[AYANE] 去猎食：', entity.name || entity.mobType);
  const deathPos = entity.position.clone();
  try {
    // 走到动物身边
    await bot.pathfinder.goto(new goals.GoalNear(entity.position.x, entity.position.y, entity.position.z, 2));
    // 攻击直到死亡（徒手打猪/牛要 ~10 下）
    for (let i = 0; i < 22; i++) {
      const cur = bot.entities[entity.id];
      if (!cur || !cur.isValid) break;
      await bot.lookAt(cur.position.offset(0, cur.height, 0));
      try { bot.attack(cur, true); } catch (e) {}
      await sleep(500);
    }
    await sleep(1200);
    // 走回尸体位置，让掉落物自动捡起
    try { await bot.pathfinder.goto(new goals.GoalNear(deathPos.x, deathPos.y, deathPos.z, 1)); } catch (e) {}
    await sleep(800);
    // 捡到能吃的就吃
    const edible = findEdible();
    if (edible) await eat(edible);
    return true;
  } catch (e) {
    console.log('[AYANE] 猎食失败', e.message);
    return false;
  }
}

function sleep(ms) { return new Promise(r => setTimeout(r, ms)); }

// ---------------- 实况动作日志 ----------------
// 离散事件（吃/猎/逃/喝）每次必记；连续状态（游荡/夜里）按文本去重，避免每秒刷屏。
// 心跳（mainLoop 里每 10 秒一条）只 push，不改 activity，保证实况流在稳定状态下也持续有内容。
function pushAction(kind, text) {
  Needs.actions.unshift({ at: Date.now(), kind, text });
  if (Needs.actions.length > 120) Needs.actions.length = 120;
}
function logEvent(kind, text) {
  pushAction(kind, text);
  Needs.lastText = text;
  Needs.activity = text;
  Needs.activityKind = kind;
}
function setActivity(kind, text) {
  if (Needs.activity === text) return;
  logEvent(kind, text);
}

// ---------------- 情感反射服务桥：Observation → Rust 情感反射 → 目标 ----------------
// 情绪/性格/本能映射永不离开 Rust（codex 命题D）：her.js 只做感知 + 动作，目标由 mind_server 出。
const MIND_HOST = '127.0.0.1';
const MIND_PORT = 17322;

// 识别块：把「眼前是什么」映射成稳定刺激身份键（统一命名空间 life::identity，codex 缺口2）。
// 值必须与 src/identity.rs 对齐：HOSTILE=100、FOOD=1、NONE=0——同一套语义，跨身体可共享。
function currentStimulusId(threat, hasFood) {
  if (threat) return 100; // life::identity::HOSTILE
  if (hasFood) return 1;   // life::identity::FOOD
  return 0;                // life::identity::NONE
}

// 后果反馈（outcome）的状态：跨决策帧追踪「上次动作让处境变好还是变差」。
let lastStimulusId = 0;
let lastWellbeing = 0.5;
function wellbeingNow() {
  const food = (bot.food ?? 20) / 20;
  const health = (bot.health ?? 20) / 20;
  const need = 1 - ((Needs.thirst ?? 0) + (Needs.cold ?? 0)) / 2;
  return (food + health + need) / 3; // 0..1，越高越好
}

// —— 本地控制通道（解耦：不用网页 viewer，本地程序接入控制）——
const CONTROL_PORT = 3008;
let paused = false;         // 暂停：主循环跳过决策，身体停下
let manualTarget = null;    // 手动目标 {x, z}：覆盖游荡，指挥她去哪

function stateJson() {
  const p = bot.entity ? bot.entity.position : null;
  return {
    alive: !!bot.entity,
    pos: p ? { x: Math.round(p.x), y: Math.round(p.y), z: Math.round(p.z) } : null,
    health: Math.round(bot.health || 0),
    food: Math.round(bot.food || 0),
    thirst: +(Needs.thirst || 0).toFixed(2),
    cold: +(Needs.cold || 0).toFixed(2),
    valence: +(Needs.valence || 0).toFixed(2),
    arousal: +(Needs.arousal || 0).toFixed(2),
    fear: +(Needs.fear || 0).toFixed(2),
    activity: Needs.activityKind || 'idle',
    paused,
    manual: manualTarget,
  };
}

// 2D 俯视 ASCII 地图：以她为中心、脚下那层的方块首字母（@ = 她自己）。本地程序「看」她。
function mapJson() {
  if (!bot.entity) return { ok: false, msg: 'not alive' };
  const p = bot.entity.position;
  const y = Math.floor(p.y);
  const R = 10;
  const grid = [];
  for (let dz = -R; dz <= R; dz++) {
    let row = '';
    for (let dx = -R; dx <= R; dx++) {
      if (dx === 0 && dz === 0) { row += '@'; continue; }
      const b = bot.blockAt(new Vec3(Math.floor(p.x) + dx, y, Math.floor(p.z) + dz), false);
      row += b && b.name ? b.name[0] : '.';
    }
    grid.push(row);
  }
  return { map: grid, center: { x: Math.floor(p.x), y, z: Math.floor(p.z) } };
}

function startControlServer() {
  const net = require('net');
  const server = net.createServer((socket) => {
    socket.setEncoding('utf8');
    let buf = '';
    socket.on('data', (chunk) => {
      buf += chunk;
      let idx;
      while ((idx = buf.indexOf('\n')) >= 0) {
        const line = buf.slice(0, idx).trim();
        buf = buf.slice(idx + 1);
        let cmd = null;
        try { cmd = JSON.parse(line); } catch (e) { cmd = null; }
        let resp;
        if (!cmd) {
          resp = { ok: false, msg: 'bad json' };
        } else if (cmd.cmd === 'get') {
          resp = stateJson();
        } else if (cmd.cmd === 'map') {
          resp = mapJson();
        } else if (cmd.cmd === 'goto' && typeof cmd.x === 'number' && typeof cmd.z === 'number') {
          manualTarget = { x: cmd.x, z: cmd.z };
          paused = false;
          resp = { ok: true, msg: 'goto ' + cmd.x + ',' + cmd.z };
        } else if (cmd.cmd === 'stop') {
          paused = true;
          bot.pathfinder.setGoal(null);
          resp = { ok: true, msg: 'paused' };
        } else if (cmd.cmd === 'resume') {
          paused = false;
          manualTarget = null;
          resp = { ok: true, msg: 'resumed' };
        } else if (cmd.cmd === 'clear') {
          manualTarget = null;
          resp = { ok: true, msg: 'cleared manual target' };
        } else if (cmd.cmd === 'chop') {
          // 任务原语：砍最近的树（工具使用第一刀）。任务期间暂停主循环，避免 decide 干扰。
          paused = true;
          manualTarget = null;
          chopNearestTree().then(ok => {
            paused = false;
            try { socket.write(JSON.stringify({ ok, msg: ok ? '砍了树' : '没砍到' }) + '\n'); } catch (e) {}
          });
          return; // 异步任务，不立即写 resp
        } else if (cmd.cmd === 'craft') {
          paused = true;
          manualTarget = null;
          craftPlanks().then(ok => {
            paused = false;
            try { socket.write(JSON.stringify({ ok, msg: ok ? '合成了木板' : '没合成' }) + '\n'); } catch (e) {}
          });
          return;
        } else if (cmd.cmd === 'place') {
          paused = true;
          manualTarget = null;
          placePlanks().then(ok => {
            paused = false;
            try { socket.write(JSON.stringify({ ok, msg: ok ? '放了方块' : '没放' }) + '\n'); } catch (e) {}
          });
          return;
        } else if (cmd.cmd === 'build') {
          // 任务树：造小木屋。任务期间暂停主循环，避免 decide 干扰（实测暴露的 bug）。
          paused = true;
          manualTarget = null;
          runGoal('build_hut').then(ok => {
            paused = false;
            try { socket.write(JSON.stringify({ ok, msg: ok ? '小木屋完成' : '任务失败' }) + '\n'); } catch (e) {}
          });
          return;
        } else if (cmd.cmd === 'mine') {
          // 挖矿：挖最近的矿石/石头（自动换镐）。
          paused = true;
          manualTarget = null;
          mineBlock(['_ore', 'stone', 'cobblestone'], 20).then(ok => {
            paused = false;
            try { socket.write(JSON.stringify({ ok, msg: ok ? '挖了方块' : '没挖到' }) + '\n'); } catch (e) {}
          });
          return;
        } else if (cmd.cmd === 'collect') {
          // 拾取掉落物。
          paused = true;
          manualTarget = null;
          collectDrops().then(ok => {
            paused = false;
            try { socket.write(JSON.stringify({ ok, msg: ok ? '捡了东西' : '附近没掉落物' }) + '\n'); } catch (e) {}
          });
          return;
        } else if (cmd.cmd === 'fish') {
          // 钓鱼。
          paused = true;
          manualTarget = null;
          fishOnce().then(ok => {
            paused = false;
            try { socket.write(JSON.stringify({ ok, msg: ok ? '钓鱼有收获' : '没钓到' }) + '\n'); } catch (e) {}
          });
          return;
        } else if (cmd.cmd === 'farm') {
          paused = true; manualTarget = null;
          farmOnce().then(ok => { paused = false; try { socket.write(JSON.stringify({ ok, msg: ok ? '收了作物' : '没作物' }) + '\n'); } catch (e) {} });
          return;
        } else if (cmd.cmd === 'shear') {
          paused = true; manualTarget = null;
          shearSheep().then(ok => { paused = false; try { socket.write(JSON.stringify({ ok, msg: ok ? '剪了羊毛' : '没羊' }) + '\n'); } catch (e) {} });
          return;
        } else if (cmd.cmd === 'milk') {
          paused = true; manualTarget = null;
          milkCow().then(ok => { paused = false; try { socket.write(JSON.stringify({ ok, msg: ok ? '挤了奶' : '没牛' }) + '\n'); } catch (e) {} });
          return;
        } else if (cmd.cmd === 'torch') {
          paused = true; manualTarget = null;
          placeTorch().then(ok => { paused = false; try { socket.write(JSON.stringify({ ok, msg: ok ? '插了火把' : '没火把' }) + '\n'); } catch (e) {} });
          return;
        } else if (cmd.cmd === 'breed') {
          paused = true; manualTarget = null;
          breedAnimals().then(ok => { paused = false; try { socket.write(JSON.stringify({ ok, msg: ok ? '喂了动物' : '没可喂' }) + '\n'); } catch (e) {} });
          return;
        } else if (cmd.cmd === 'fire') {
          paused = true; manualTarget = null;
          extinguishFire().then(ok => { paused = false; try { socket.write(JSON.stringify({ ok, msg: ok ? '灭了火' : '没火' }) + '\n'); } catch (e) {} });
          return;
        } else if (cmd.cmd === 'auto') {
          // 自动模式开关：开启后她按效用决策自主行动（效用分 argmax：战斗/生存/采集/资源/农牧/守夜/探索）。
          autoMode = !autoMode;
          paused = false;
          manualTarget = null;
          resp = { ok: true, msg: autoMode ? '自动模式已开' : '自动模式已关' };
        } else {
          resp = { ok: false, msg: 'unknown cmd: ' + (cmd.cmd || '') };
        }
        socket.write(JSON.stringify(resp) + '\n');
      }
    });
    socket.on('error', () => {});
  });
  server.listen(CONTROL_PORT, '127.0.0.1', () => {
    console.log('[AYANE] 本地控制通道已开：127.0.0.1:' + CONTROL_PORT);
  });
}

function mindRequest(obs) {
  return new Promise((resolve) => {
    const net = require('net');
    let settled = false;
    const done = (r) => { if (!settled) { settled = true; resolve(r); } }; // 防双 resolve（error+timeout 竞态）
    const client = net.connect(MIND_PORT, MIND_HOST, () => {
      client.write(JSON.stringify(obs) + '\n');
    });
    let buf = '';
    client.on('data', (chunk) => {
      buf += chunk;
      if (buf.includes('\n')) {
        try { done(JSON.parse(buf.trim())); } catch (e) { done(null); }
        client.end();
      }
    });
    client.on('error', () => done(null));
    // 本地 TCP 应毫秒级响应，5000ms 超时给足余量（原 2000 偏紧，慢时误判断开）。
    client.setTimeout(5000, () => { client.end(); done(null); });
  });
}

// ---------------- 决策：目标由 Rust 情感反射出（非硬编码决策分支） ----------------
async function decide() {
  // 1. 语义感知（画面识别 = 结构化视野，非像素）：自身状态 + 需求 + 威胁 + 性格 + 食物名。
  const threat = nearestHostile(24);
  const isNight = !!(bot.time && bot.time.timeOfDay > 13000 && bot.time.timeOfDay < 23000);
  const edibleNames = (mcData && mcData.foodsArray)
    ? bot.inventory.items()
        .filter(it => mcData.foodsArray.some(f => f.id === it.type))
        .map(it => it.name)
    : [];
  // 后果反馈（outcome）：上次动作让「处境」（食物/血/需求）变好(+)还是变差(−)。
  // 诚实口径：这是 wellbeing 差分的粗糙后果代理，不是因果后果——够驱动 RW 学「这个刺激大致好/坏」。
  const wellbeing = wellbeingNow();
  const outcome = lastStimulusId !== 0 ? (wellbeing - lastWellbeing) : null;

  const obs = {
    health: bot.health ?? 20,
    food: bot.food ?? 20,
    thirst: Needs.thirst ?? 0,
    cold: Needs.cold ?? 0,
    is_night: isNight,
    threat_distance: threat ? threat.dist : null,
    has_food: !!findEdible(),
    food_names: edibleNames, // 供 Rust 常识选最好吃的
    risk_aversion: 1.0, // 性格，后续从 alaya/aesthetics 继承演化
    stimulus_id: currentStimulusId(threat, !!findEdible()), // 识别块：眼前是什么 → 身份键
    outcome, // 上次动作后果（null=首帧/无刺激，服务端不学习）
  };

  // 记录本轮状态，供下一帧算 outcome。
  lastStimulusId = obs.stimulus_id;
  lastWellbeing = wellbeing;

  // 2. 情感反射服务（Rust）：Observation → Response（目标 + 情绪数值）。
  const resp = await mindRequest(obs);
  if (!resp) {
    // 情感反射服务不可达：明确记录（不静默 rest），退到保守动作等恢复。
    console.log('[AYANE] 情感反射服务不可达（127.0.0.1:17322），保守休息');
    setActivity('rest', '情感反射服务失联，保守休息');
    return;
  }
  const goal = resp.goal;
  Needs.valence = resp.valence;
  Needs.arousal = resp.arousal;
  Needs.curiosity = resp.curiosity;
  Needs.fear = resp.fear; // 恐惧由 Rust 出，JS 不再另算（统一情绪模型）
  if (isNight) Needs.cold = Math.min(1, Needs.cold + 0.003);
  else Needs.cold = Math.max(0, Needs.cold - 0.004);

  // 3. 目标 → 通用动作原语（执行层，非决策层）。
  switch (goal) {
    case 'flee': {
      if (threat) {
        // 有血就战斗（攻击+拉扯+疾步），血少就疾步逃命。
        if (bot.health > 10) {
          await fight(threat.entity);
        } else {
          logEvent('danger', '有危险（' + threat.entity.name + '），转身逃命');
          await flee(threat.entity);
        }
      }
      break;
    }
    case 'eat': {
      // 优先吃 Rust 常识选出的最好食物（饱食点最高），退回 findEdible。
      const preferred = resp.preferred_food;
      const f = preferred
        ? bot.inventory.items().find(it => it.name === preferred) || findEdible()
        : findEdible();
      if (f) {
        await eat(f);
        rememberGoodSpot();
      } else {
        const animals = nearbyAnimals(48);
        if (animals.length) {
          await hunt(animals[0]);
          rememberGoodSpot();
        } else {
          const items = nearbyFoodItems(8);
          if (items.length) {
            const t = items[0].entity;
            setActivity('food', '去捡地上的食物');
            try { await bot.pathfinder.goto(new goals.GoalNear(t.position.x, t.position.y, t.position.z, 1)); } catch (e) {}
            rememberGoodSpot();
          } else {
            // 求生记忆：有记住的资源点就回去，不再盲目游荡饿死。
            if (survivalMemory.lastGood) {
              setActivity('move', '饿了，回资源点');
              manualTarget = survivalMemory.lastGood;
              wander(4);
            } else {
              setActivity('move', '饿着肚子，找食物');
              wander(24);
            }
          }
        }
      }
      break;
    }
    case 'explore': {
      // 渴/冷优先：真需求驱动，而不是无目的游荡。
      if (Needs.thirst > 0.7) {
        const water = findNearbyWater(12);
        if (water) {
          setActivity('drink', '渴了，去找水');
          try { await bot.pathfinder.goto(new goals.GoalNearXZ(water.x, water.z, 1)); } catch (e) {}
          // 到了水边 → 喝：渴降。
          Needs.thirst = Math.max(0, Needs.thirst - 0.5);
          Needs.drinkCount += 1;
        } else {
          setActivity('move', '渴，到处找水');
          wander(20);
        }
      } else if (Needs.cold > 0.7) {
        setActivity('move', '冷了，找暖处');
        wander(16);
        Needs.cold = Math.max(0, Needs.cold - 0.2); // 靠近光/树回暖
      } else {
        setActivity('move', '探索');
        // 好奇（Rust 出）→ 探索半径：越好奇走得越远。
        const radius = 8 + (resp.curiosity || 0) * 24;
        wander(radius);
      }
      break;
    }
    case 'rest': {
      setActivity('rest', '休息');
      break;
    }
    default: {
      setActivity('move', '游荡');
      wander(16);
    }
  }
}

function findNearbyWater(maxDist) {
  if (!mcData) return null;
  const p = bot.entity.position;
  const r = 12;
  for (let dx = -r; dx <= r; dx += 4) {
    for (let dz = -r; dz <= r; dz += 4) {
      const x = Math.floor(p.x) + dx, z = Math.floor(p.z) + dz;
      const y = Math.floor(p.y);
      if (isWater(new Vec3(x, y, z)) || isWater(new Vec3(x, y - 1, z))) {
        const d = Math.hypot(dx, dz);
        if (d <= maxDist) return { x, y, z, dist: d };
      }
    }
  }
  return null;
}

// 任务原语：找最近的树（原木方块）→ 走过去 → 挖（工具使用第一刀：砍树）。
// 返回 {x,y,z} 或 null。用结构化感知（blockAt 查方块名），不是像素。
function findNearestLog() {
  return findNearestBlock(['_log'], 20);
}

// 通用找方块：找名字以任意后缀结尾的最近方块（砍树/挖矿共用）。
function findNearestBlock(suffixes, R) {
  if (!mcData) return null;
  const p = bot.entity.position;
  let best = null;
  for (let dx = -R; dx <= R; dx++) {
    for (let dz = -R; dz <= R; dz++) {
      for (let dy = -1; dy <= 4; dy++) {
        const x = Math.floor(p.x) + dx, y = Math.floor(p.y) + dy, z = Math.floor(p.z) + dz;
        const b = bot.blockAt(new Vec3(x, y, z), false);
        if (b && b.name && suffixes.some(s => b.name.endsWith(s))) {
          const d = Math.hypot(dx, dz);
          if (!best || d < best.d) best = { x, y, z, d };
        }
      }
    }
  }
  return best;
}

// 按方块类型自动切换主手工具（Maid Survival 的核心能力）：原木→斧，矿石/石头→镐。
function equipToolFor(blockName) {
  if (!blockName) return null;
  let suffix = null;
  if (blockName.endsWith('_log')) suffix = '_axe';
  else if (blockName.includes('ore') || blockName === 'stone' || blockName === 'cobblestone') suffix = '_pickaxe';
  if (!suffix) return null;
  const tool = bot.inventory.items().find(i => i.name && i.name.endsWith(suffix));
  if (tool) { try { bot.equip(tool, 'hand'); } catch (e) {} }
  return tool;
}

// 挖矿/挖方块：找到指定类型的方块→走→换工具→挖。
async function mineBlock(suffixes, R) {
  const target = findNearestBlock(suffixes, R || 20);
  if (!target) return false;
  setActivity('mine', '挖方块');
  try {
    await bot.pathfinder.goto(new goals.GoalNear(target.x, target.y, target.z, 2));
    const block = bot.blockAt(new Vec3(target.x, target.y, target.z), false);
    if (block) {
      equipToolFor(block.name);
      await bot.dig(block);
      logEvent('task', '挖了 ' + block.name);
      return true;
    }
    return false;
  } catch (e) {
    return false;
  }
}

// 拾取掉落物：找附近的物品实体，走过去自动捡起。
async function collectDrops() {
  const p = bot.entity.position;
  let nearest = null;
  for (const id in bot.entities) {
    const e = bot.entities[id];
    if (!e || e === bot.entity) continue;
    if (e.objectType === 'Item' || (e.name && e.name.toLowerCase() === 'item')) {
      const d = e.position.distanceTo(p);
      if (d < 16 && (!nearest || d < nearest.d)) nearest = { e, d };
    }
  }
  if (!nearest) { setActivity('collect', '附近没掉落物'); return false; }
  setActivity('collect', '捡掉落物');
  try {
    await bot.pathfinder.goto(new goals.GoalNearXZ(nearest.e.position.x, nearest.e.position.z, 1));
    return true; // 靠近后 mineflayer 自动拾取
  } catch (e) {
    return false;
  }
}

// 钓鱼：挥竿→等→收竿。需附近有水。
async function fishOnce() {
  setActivity('fish', '钓鱼');
  try {
    await bot.fish();
    logEvent('task', '钓鱼有收获');
    return true;
  } catch (e) {
    return false;
  }
}

// 通用找实体：找名字匹配的最近实体（剪羊毛/挤奶/繁殖共用）。
function findNearbyEntity(names, maxDist) {
  const p = bot.entity.position;
  let best = null;
  for (const id in bot.entities) {
    const e = bot.entities[id];
    if (!e || e === bot.entity) continue;
    const n = (e.name || '').toLowerCase();
    if (names.some(s => n.includes(s))) {
      const d = e.position.distanceTo(p);
      if (d <= maxDist && (!best || d < best.d)) best = { e, d };
    }
  }
  return best ? best.e : null;
}

// 农场（简化）：收获成熟作物（小麦/胡萝卜/土豆）。
async function farmOnce() {
  if (!mcData) return false;
  setActivity('farm', '农场收获');
  const p = bot.entity.position;
  const crops = ['wheat', 'carrots', 'potatoes'];
  for (let dx = -14; dx <= 14; dx++) {
    for (let dz = -14; dz <= 14; dz++) {
      const b = bot.blockAt(new Vec3(Math.floor(p.x) + dx, Math.floor(p.y), Math.floor(p.z) + dz), false);
      if (b && crops.some(c => b.name === c)) {
        try {
          await bot.pathfinder.goto(new goals.GoalNear(b.position.x, b.position.y, b.position.z, 2));
          await bot.dig(b);
          logEvent('task', '收获了作物');
          return true;
        } catch (e) { return false; }
      }
    }
  }
  setActivity('farm', '附近没成熟作物');
  return false;
}

// 剪羊毛：找羊→走过去→拿剪刀→右键剪。
async function shearSheep() {
  const sheep = findNearbyEntity(['sheep'], 16);
  if (!sheep) { setActivity('shear', '附近没羊'); return false; }
  setActivity('shear', '剪羊毛');
  try {
    await bot.pathfinder.goto(new goals.GoalNear(sheep.position.x, sheep.position.y, sheep.position.z, 2));
    const shears = bot.inventory.items().find(i => i.name === 'shears');
    if (shears) { try { await bot.equip(shears, 'hand'); } catch (e) {} }
    await bot.activateEntity(sheep);
    logEvent('task', '剪了羊毛');
    return true;
  } catch (e) { return false; }
}

// 挤奶：找牛→走过去→拿桶→右键挤。
async function milkCow() {
  const cow = findNearbyEntity(['cow', 'mooshroom'], 16);
  if (!cow) { setActivity('milk', '附近没牛'); return false; }
  setActivity('milk', '挤奶');
  try {
    await bot.pathfinder.goto(new goals.GoalNear(cow.position.x, cow.position.y, cow.position.z, 2));
    const bucket = bot.inventory.items().find(i => i.name === 'bucket');
    if (bucket) { try { await bot.equip(bucket, 'hand'); } catch (e) {} }
    await bot.activateEntity(cow);
    logEvent('task', '挤了奶');
    return true;
  } catch (e) { return false; }
}

// 插火把：拿火把→放在脚下方块上（照亮脚下）。
async function placeTorch() {
  const torch = bot.inventory.items().find(i => i.name === 'torch');
  if (!torch) { setActivity('torch', '没火把'); return false; }
  setActivity('torch', '插火把');
  try {
    await bot.equip(torch, 'hand');
  } catch (e) {}
  const refBlock = bot.blockAt(bot.entity.position.offset(0, -1, 0), false);
  if (!refBlock) return false;
  try {
    await bot.placeBlock(refBlock, new Vec3(0, 1, 0));
    logEvent('task', '插了火把');
    return true;
  } catch (e) { return false; }
}

// 远程弓：拿弓→面向→拉弓蓄力→放箭。
async function shootBow(mob) {
  const bow = bot.inventory.items().find(i => i.name === 'bow');
  if (!bow) return false;
  setActivity('bow', '远程射击');
  try {
    await bot.equip(bow, 'hand');
    await bot.lookAt(mob.position.offset(0, mob.height || 1, 0));
    await bot.activateItem(); // 拉弓
    await sleep(800); // 蓄力
    await bot.deactivateItem(); // 放箭
    return true;
  } catch (e) { return false; }
}

// 繁殖（简化）：找附近动物→拿对应食物→喂（真繁殖需两只，这里只做「喂」）。
async function breedAnimals() {
  const foodMap = [
    { animals: ['cow', 'sheep', 'mooshroom'], food: 'wheat' },
    { animals: ['pig'], food: 'carrot' },
    { animals: ['chicken'], food: 'wheat_seeds' },
  ];
  for (const m of foodMap) {
    const animal = findNearbyEntity(m.animals, 16);
    if (!animal) continue;
    const food = bot.inventory.items().find(i => i.name === m.food);
    if (!food) continue;
    setActivity('breed', '喂动物');
    try {
      await bot.pathfinder.goto(new goals.GoalNear(animal.position.x, animal.position.y, animal.position.z, 2));
      await bot.equip(food, 'hand');
      await bot.activateEntity(animal);
      logEvent('task', '喂了动物');
      return true;
    } catch (e) { return false; }
  }
  setActivity('breed', '附近没可喂的动物');
  return false;
}

// 灭火：找火方块→走→挖掉。
async function extinguishFire() {
  const fire = findNearestBlock(['fire'], 16);
  if (!fire) { setActivity('fire', '附近没火'); return false; }
  setActivity('fire', '灭火');
  try {
    await bot.pathfinder.goto(new goals.GoalNear(fire.x, fire.y, fire.z, 2));
    const block = bot.blockAt(new Vec3(fire.x, fire.y, fire.z), false);
    if (block) { await bot.dig(block); logEvent('task', '灭了火'); return true; }
    return false;
  } catch (e) { return false; }
}

// 砍树：找到→走→挖。返回 true/false（供任务树组合）。
async function chopNearestTree() {
  const log = findNearestLog();
  if (!log) { setActivity('chop', '附近没树'); return false; }
  setActivity('chop', '砍树');
  try {
    await bot.pathfinder.goto(new goals.GoalNear(log.x, log.y, log.z, 2));
    const block = bot.blockAt(new Vec3(log.x, log.y, log.z), false);
    if (block) {
      equipToolFor(block.name); // 自动换斧
      await bot.dig(block);
      logEvent('task', '砍倒了一棵树');
      rememberGoodSpot(); // 记住这里有树（资源点）
      return true;
    }
    return false;
  } catch (e) {
    return false;
  }
}

// 任务原语：合成木板（原木 → 木板，2x2 配方，无需工作台）。
async function craftPlanks() {
  if (!mcData) return false;
  const planksId = mcData.itemsByName['oak_planks']?.id;
  const logId = mcData.itemsByName['oak_log']?.id;
  if (planksId === undefined || logId === undefined) return false;
  const log = bot.inventory.items().find(i => i.type === logId);
  if (!log) { setActivity('craft', '没原木，先砍树'); return false; }
  const recipe = bot.recipesFor(planksId, null, 4, null)[0];
  if (!recipe) { setActivity('craft', '没配方'); return false; }
  setActivity('craft', '合成木板');
  try {
    await bot.craft(recipe, 1, null);
    logEvent('task', '合成了木板');
    return true;
  } catch (e) {
    return false;
  }
}

// 任务原语：放方块——把手中的木板放在脚下方块上面。
async function placePlanks() {
  if (!mcData) return false;
  const planksId = mcData.itemsByName['oak_planks']?.id;
  const item = bot.inventory.items().find(i => i.type === planksId);
  if (!item) { setActivity('place', '没木板，先合成'); return false; }
  try {
    await bot.equip(item, 'hand');
  } catch (e) { /* 有些版本 equip 不返回 promise */ }
  // 放在「面前一格」的地面上，不是脚下（脚下会被自己挡住，放不进去——实测暴露的 bug）。
  const p = bot.entity.position;
  const yaw = bot.entity.yaw * Math.PI / 180;
  const ax = Math.floor(p.x - Math.sin(yaw));
  const az = Math.floor(p.z - Math.cos(yaw));
  const refBlock = bot.blockAt(new Vec3(ax, Math.floor(p.y) - 1, az), false);
  if (!refBlock) { setActivity('place', '面前没地面'); return false; }
  setActivity('place', '放方块');
  try {
    await bot.placeBlock(refBlock, new Vec3(0, 1, 0));
    logEvent('task', '放了一块木板');
    return true;
  } catch (e) {
    return false;
  }
}

// ================= 任务树（简单 HTN：目标 → 顺序子任务 → 执行） =================

function countItem(itemId) {
  return bot.inventory.items().filter(i => i.type === itemId).reduce((s, i) => s + i.count, 0);
}

// 组合任务（由原语拼成）。
const TASKS = {
  // 收集 N 个原木（砍树直到背包够）。
  async collectLogs(n) {
    const logId = mcData.itemsByName['oak_log']?.id;
    if (logId === undefined) return false;
    while (countItem(logId) < n) {
      if (!(await chopNearestTree())) return false;
    }
    return true;
  },
  // 合成 N 个木板。
  async craftPlanksN(n) {
    const planksId = mcData.itemsByName['oak_planks']?.id;
    if (planksId === undefined) return false;
    while (countItem(planksId) < n) {
      if (!(await craftPlanks())) return false;
    }
    return true;
  },
  // 放 w×d 地板：从脚下起点铺一个 w×d 的木板网格（按坐标放，不是一字排开）。
  async placeFloor(w, d) {
    const planksId = mcData.itemsByName['oak_planks']?.id;
    if (planksId === undefined) return false;
    const item = bot.inventory.items().find(i => i.type === planksId);
    if (!item) return false;
    try { await bot.equip(item, 'hand'); } catch (e) {}
    const p = bot.entity.position;
    const sx = Math.floor(p.x), sy = Math.floor(p.y), sz = Math.floor(p.z);
    for (let dx = 0; dx < w; dx++) {
      for (let dz = 0; dz < d; dz++) {
        const tx = sx + dx, tz = sz + dz;
        try { await bot.pathfinder.goto(new goals.GoalNear(tx, sy, tz, 1)); } catch (e) {}
        // 放地板：参考脚下方块，把木板放在它上面（= 脚所在那层）。
        const refBlock = bot.blockAt(new Vec3(tx, sy - 1, tz), false);
        if (!refBlock) continue;
        try { await bot.placeBlock(refBlock, new Vec3(0, 1, 0)); } catch (e) {}
      }
    }
    return true;
  },

  // 砌墙：地板四周一圈，height 层高（默认 2 层），留一个门洞（默认 (0,1) 每层都不放）。
  async placeWalls(w, d, height) {
    const planksId = mcData.itemsByName['oak_planks']?.id;
    if (planksId === undefined) return false;
    const item = bot.inventory.items().find(i => i.type === planksId);
    if (!item) return false;
    try { await bot.equip(item, 'hand'); } catch (e) {}
    const p = bot.entity.position;
    const sx = Math.floor(p.x), sy = Math.floor(p.y), sz = Math.floor(p.z);
    for (let layer = 0; layer < height; layer++) {
      for (let dx = 0; dx < w; dx++) {
        for (let dz = 0; dz < d; dz++) {
          const isEdge = (dx === 0 || dx === w - 1 || dz === 0 || dz === d - 1);
          if (!isEdge) continue;
          if (dx === 0 && dz === 1) continue; // 门洞（每层都留）
          const tx = sx + dx, tz = sz + dz;
          // 参考方块 = 目标下方那层：layer 0 参考地板(sy)，layer 1 参考下层墙(sy+1)。
          const refY = sy + layer;
          const refBlock = bot.blockAt(new Vec3(tx, refY, tz), false);
          if (!refBlock) continue;
          try { await bot.placeBlock(refBlock, new Vec3(0, 1, 0)); } catch (e) {}
        }
      }
    }
    return true;
  },

  // 盖屋顶：墙顶上一整层 w×d 木板（屋顶在墙最高层的上方）。
  async placeRoof(w, d) {
    const planksId = mcData.itemsByName['oak_planks']?.id;
    if (planksId === undefined) return false;
    const item = bot.inventory.items().find(i => i.type === planksId);
    if (!item) return false;
    try { await bot.equip(item, 'hand'); } catch (e) {}
    const p = bot.entity.position;
    const sx = Math.floor(p.x), sy = Math.floor(p.y), sz = Math.floor(p.z);
    const roofY = sy + 2; // 墙 2 层高：屋顶在 Y+2 的上方（参考 Y+2 的墙顶，放 Y+3）
    for (let dx = 0; dx < w; dx++) {
      for (let dz = 0; dz < d; dz++) {
        const tx = sx + dx, tz = sz + dz;
        // 参考 = 屋顶下方那层（墙最高层 sy+2）。
        const refBlock = bot.blockAt(new Vec3(tx, roofY, tz), false);
        if (!refBlock) continue;
        try { await bot.placeBlock(refBlock, new Vec3(0, 1, 0)); } catch (e) {}
      }
    }
    return true;
  },
};

// 任务树：高层目标 → 步骤序列。
const GOAL_TREE = {
  build_hut: {
    label: '造 3×3 木屋（地板+2层墙+屋顶）',
    steps: [
      { name: '砍 8 棵树', fn: () => TASKS.collectLogs(8) },
      { name: '合成 32 块木板', fn: () => TASKS.craftPlanksN(32) },
      { name: '铺 3×3 地板（9 块）', fn: () => TASKS.placeFloor(3, 3) },
      { name: '砌 2 层墙（留门）', fn: () => TASKS.placeWalls(3, 3, 2) },
      { name: '盖屋顶（9 块）', fn: () => TASKS.placeRoof(3, 3) },
    ],
  },
};

// 执行一个高层目标：按步骤顺序跑，任何一步失败即停。
async function runGoal(goalName) {
  const tree = GOAL_TREE[goalName];
  if (!tree) return false;
  setActivity('task', '任务：' + tree.label);
  for (const step of tree.steps) {
    setActivity('task', step.name);
    if (!(await step.fn())) {
      setActivity('task', '失败于：' + step.name);
      return false;
    }
  }
  setActivity('task', tree.label + ' 完成');
  logEvent('task', tree.label + ' 完成');
  return true;
}

function wander(radius) {
  const p = bot.entity.position;
  let x, z;
  if (manualTarget) {
    // 手动目标：本地控制台 goto 指挥她去哪。
    x = manualTarget.x;
    z = manualTarget.z;
  } else {
    x = p.x + (Math.random() * 2 - 1) * radius;
    z = p.z + (Math.random() * 2 - 1) * radius;
  }
  try {
    // GoalNearXZ 只约束 XZ、Y 交给寻路——随机目标不再因 Y 不可达而原地打转。
    bot.pathfinder.setGoal(new goals.GoalNearXZ(x, z, 2));
  } catch (e) {}
}

// 自动模式：效用决策（argmax）——不是固定优先级顺序，而是给每个动作算「效用分」，
// 选效用最高的。这是「决策」（算价值选最大），不是「反射」（固定顺序）。
let autoMode = false;

// 是否夜晚（日程调度的基础：夜=守夜/休息，昼=工作）。
function isNight() {
  return bot.time && (bot.time.timeOfDay > 13000 && bot.time.timeOfDay < 23000);
}

// 战斗索敌优先级（复刻 TLM Combat Plus）：正在攻击她的 > 最近的。
function nearestHostileSmart(maxDist) {
  let best = null;
  for (const id in bot.entities) {
    const e = bot.entities[id];
    if (!e || e === bot.entity) continue;
    if (!HOSTILE_MOBS.has(e.name)) continue;
    const d = e.position.distanceTo(bot.entity.position);
    if (d > maxDist) continue;
    const attacking = d < 3; // 离得近=正在攻击她
    const score = (attacking ? 1000 : 0) - d; // 攻击者 > 最近的
    if (!best || score > best.score) best = { entity: e, dist: d, score };
  }
  return best ? best.entity : null;
}

// 效用分：每个动作的「现在值不值得做」= 需求紧迫度 + 环境机会。
function actionUtilities() {
  const threat = nearestHostileSmart(24);
  const hungry = bot.food < 6 ? (6 - bot.food) / 6 : 0;
  const thirsty = Needs.thirst > 0.5 ? (Needs.thirst - 0.5) / 0.5 : 0;
  const cold = Needs.cold > 0.5 ? (Needs.cold - 0.5) / 0.5 : 0;
  const survival = Math.max(hungry, thirsty, cold);
  const hasLog = findNearestLog() !== null;
  const night = isNight();
  return [
    { name: 'fight', score: threat ? 1.0 : 0, act: async () => { if (bot.health > 10) await fight(threat); else await flee(threat); } },
    { name: 'survival', score: survival * 0.95, act: async () => { await autoSurvive(); } },
    { name: 'collect', score: 0.5, act: async () => { await collectDrops(); } },
    { name: 'resource', score: hasLog && !night ? 0.4 : 0, act: async () => { await chopNearestTree(); } },
    { name: 'farm', score: !night ? 0.3 : 0, act: async () => { await farmOnce(); } },
    { name: 'shear', score: !night ? 0.25 : 0, act: async () => { await shearSheep(); } },
    { name: 'milk', score: !night ? 0.25 : 0, act: async () => { await milkCow(); } },
    { name: 'rest', score: night ? 0.35 : 0.05, act: async () => { setActivity('rest', '守夜'); } },
    { name: 'explore', score: night ? 0.02 : 0.1, act: async () => { await wander(16); } },
  ];
}

// 生存动作（饿/渴/冷 里最急的那个）。
async function autoSurvive() {
  if (bot.food < 6) {
    const f = findEdible();
    if (f) { await eat(f); rememberGoodSpot(); return; }
    const animals = nearbyAnimals(48);
    if (animals.length) { await hunt(animals[0]); rememberGoodSpot(); return; }
    await collectDrops();
    return;
  }
  if (Needs.thirst > 0.5) {
    const water = findNearbyWater(12);
    if (water) {
      setActivity('drink', '渴了喝水');
      try { await bot.pathfinder.goto(new goals.GoalNearXZ(water.x, water.z, 1)); } catch (e) {}
      Needs.thirst = Math.max(0, Needs.thirst - 0.5);
      Needs.drinkCount++;
    } else await wander(20);
  }
}

async function autoDecide() {
  const actions = actionUtilities();
  // 选效用最高的动作。
  const best = actions.reduce((a, b) => a.score > b.score ? a : b);
  await best.act();
}

// ---------------- 主循环：需求推进 + 决策 + 情绪 + 落盘 ----------------
async function mainLoop() {
  while (true) {
    await sleep(300); // 行动频率：1s → 300ms（更频繁地感知+决策）
    if (!bot.entity || !mcData) continue;

    // 暂停：本地控制台 stop 后，身体停下、不决策（但需求仍在涨）。
    if (paused) continue;

    Needs.tick();
    Needs.survivedTicks += 1;

    // 泡水 → 冷（需求，非情绪）；恐惧由 Rust 情感反射出，JS 不再另算。
    const head = bot.entity.position.offset(0, bot.entity.height, 0);
    if (isWater(head)) {
      Needs.cold = Math.min(1, Needs.cold + 0.01);
      try { bot.setControlState('jump', true); setTimeout(() => bot.setControlState('jump', false), 800); } catch (e) {}
    }

    // 情绪（valence/arousal/fear/curiosity）统一由 Rust 情感反射出，JS 不另算。
    const foodLvl = bot.food / 20;
    const healthLvl = bot.health / 20;

    // 决策（不阻塞太久：每 tick 最多做一件动作）
    try { await (autoMode ? autoDecide() : decide()); } catch (e) { console.log('[AYANE] 决策异常', e.message); }

    // 心跳：每 10 秒记一条实况（带位置+需求），稳定状态下实况流也不会空
    if (Needs.survivedTicks % 10 === 0) {
      const p = bot.entity.position;
      const base = Needs.activity || '活动';
      pushAction(
        Needs.activityKind || 'move',
        base + ' · (' + Math.round(p.x) + ',' + Math.round(p.z) + ') · 饿' + Needs.hunger.toFixed(2) + ' 渴' + Needs.thirst.toFixed(2) + ' 血' + Math.round(bot.health)
      );
    }

    // 落盘（每 3 秒）
    if (Needs.survivedTicks % 3 === 0) {
      Needs.save();
      writeWebState(foodLvl, healthLvl);
    }
  }
}

function writeWebState(foodLvl, healthLvl) {
  const p = bot.entity.position;
  const state = {
    at: Date.now(),
    name: NAME,
    world: bot.game.dimension,
    pos: { x: Math.round(p.x * 10) / 10, y: Math.round(p.y * 10) / 10, z: Math.round(p.z * 10) / 10 },
    health: Math.round(bot.health * 10) / 10,
    food: Math.round(bot.food * 10) / 10,
    foodLvl: Math.round(foodLvl * 100) / 100,
    healthLvl: Math.round(healthLvl * 100) / 100,
    hunger: Math.round(Needs.hunger * 100) / 100,
    thirst: Math.round(Needs.thirst * 100) / 100,
    cold: Math.round(Needs.cold * 100) / 100,
    valence: Math.round(Needs.valence * 100) / 100,
    arousal: Math.round(Needs.arousal * 100) / 100,
    fear: Math.round(Needs.fear * 100) / 100,
    curiosity: Math.round(Needs.curiosity * 100) / 100,
    eatCount: Needs.eatCount,
    drinkCount: Needs.drinkCount,
    survivedTicks: Needs.survivedTicks,
    lastText: Needs.lastText,
    activity: Needs.activity,
    actions: Needs.actions.slice(0, 80),
    inventory: bot.inventory.items().map(i => i.name),
    isNight: bot.time ? (bot.time.timeOfDay > 13000 && bot.time.timeOfDay < 23000) : false,
  };
  try {
    fs.mkdirSync(path.dirname(WEB_STATE), { recursive: true });
    fs.writeFileSync(WEB_STATE, JSON.stringify(state, null, 2));
  } catch (e) {}
}

console.log('[AYANE] 身体启动，连', HOST + ':' + PORT, 'as', NAME);
mainLoop();
