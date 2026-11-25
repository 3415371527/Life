const fs = require('fs'), path = require('path');
for (const m of ['ds', 'codex', 'claude']) {
  const f = path.join(__dirname, m, 'index.html');
  if (!fs.existsSync(f)) { console.log(m.padEnd(8), 'missing'); continue; }
  const s = fs.readFileSync(f, 'utf8');
  const blocks = [...s.matchAll(/<script(?![^>]*\bsrc=)[^>]*>([\s\S]*?)<\/script>/g)].map(x => x[1]);
  const code = blocks.join('\n;\n');
  let ok = 'OK', note = '';
  try { new Function(code); } catch (e) { ok = 'FAIL'; note = e.message; }
  console.log(m.padEnd(8), 'blocks=' + blocks.length, 'js=' + code.length + 'B', ok, note);
}
