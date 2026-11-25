const mineflayer = require('mineflayer');
const bot = mineflayer.createBot({ host: '127.0.0.1', port: 25565, username: 'Scout2', auth: 'offline' });
bot.once('spawn', () => {
  setTimeout(() => {
    const pos = bot.entity.position;
    let n = 0;
    for (const id in bot.entities) {
      const e = bot.entities[id];
      if (!e || e === bot.entity) continue;
      const d = e.position.distanceTo(pos);
      if (d < 20 && (e.name === 'item' || e.type === 'object')) {
        n++;
        console.log('ITEM', JSON.stringify({ name: e.name, type: e.type, objectType: e.objectType, metadata: e.metadata && e.metadata.slice(0,3) }));
        if (n >= 3) break;
      }
    }
    process.exit(0);
  }, 5000);
});
bot.on('error', e => { console.log('err', e.message); process.exit(1); });
