const mineflayer = require('mineflayer');
const bot = mineflayer.createBot({ host: '127.0.0.1', port: 25565, username: 'Scout', auth: 'offline' });
bot.once('spawn', () => {
  setTimeout(() => {
    const pos = bot.entity.position;
    let passive = [], hostile = [], items = [];
    for (const id in bot.entities) {
      const e = bot.entities[id];
      if (!e || e === bot.entity) continue;
      const d = e.position.distanceTo(pos);
      if (d < 80) {
        if (e.type === 'mob') {
          if (['pig','cow','sheep','chicken','rabbit'].includes(e.name)) passive.push(e.name + '@' + Math.round(d));
          else if (['zombie','skeleton','spider','creeper'].includes(e.name)) hostile.push(e.name + '@' + Math.round(d));
        } else if (e.name === 'item' || e.type === 'object') {
          items.push((e.name || e.objectType) + '@' + Math.round(d));
        }
      }
    }
    console.log('被动动物(80内):', passive.length ? passive.join(', ') : '无');
    console.log('敌对怪物(80内):', hostile.length ? hostile.join(', ') : '无');
    console.log('掉落物(80内):', items.length ? items.join(', ') : '无');
    console.log('时间(ticks):', bot.time.timeOfDay, '是否夜晚:', bot.time.timeOfDay > 13000 && bot.time.timeOfDay < 23000);
    process.exit(0);
  }, 5000);
});
bot.on('error', e => { console.log('err', e.message); process.exit(1); });
