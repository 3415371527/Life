// 情感反射服务 e2e 测试：连 127.0.0.1:17322，发多组 Observation，把响应落盘到 mind-e2e.log。
// 用法：先启动 mind_server，再 `node test_mind.js`。落盘供可查验（codex 命题4 的「e2e 无佐证」）。

const net = require('net');
const fs = require('fs');

function request(obs) {
  return new Promise((resolve) => {
    const c = net.connect(17322, '127.0.0.1', () => c.write(JSON.stringify(obs) + '\n'));
    let b = '';
    c.on('data', (d) => { b += d; if (b.includes('\n')) { try { resolve(JSON.parse(b.trim())); } catch (e) { resolve(null); } c.end(); } });
    c.on('error', () => resolve(null));
    c.setTimeout(2000, () => { c.end(); resolve(null); });
  });
}

async function main() {
  const cases = [
    { name: '威胁', obs: { health: 20, food: 15, thirst: 0, cold: 0, is_night: false, threat_distance: 5, has_food: false, risk_aversion: 1.0 } },
    { name: '饿', obs: { health: 20, food: 3, thirst: 0, cold: 0, is_night: false, threat_distance: null, has_food: true, risk_aversion: 1.0 } },
    { name: '饿+无食物', obs: { health: 20, food: 3, thirst: 0, cold: 0, is_night: false, threat_distance: null, has_food: false, risk_aversion: 1.0 } },
    { name: '盈余+冒险', obs: { health: 20, food: 18, thirst: 0, cold: 0, is_night: false, threat_distance: null, has_food: true, risk_aversion: 0.0 } },
    { name: '盈余+谨慎', obs: { health: 20, food: 15, thirst: 0, cold: 0, is_night: false, threat_distance: null, has_food: true, risk_aversion: 3.0 } },
    { name: '饿+选最好食物', obs: { health: 20, food: 3, thirst: 0, cold: 0, is_night: false, threat_distance: null, has_food: true, food_names: ['apple', 'cooked_beef'], risk_aversion: 1.0 } },
  ];
  const lines = [];
  for (const c of cases) {
    const r = await request(c.obs);
    const s = `${c.name}: ${JSON.stringify(r)}`;
    lines.push(s);
    console.log(s);
  }
  fs.writeFileSync(__dirname + '/mind-e2e.log', lines.join('\n') + '\n');
  console.log('saved -> minecraft/bot/mind-e2e.log');
}

main();
