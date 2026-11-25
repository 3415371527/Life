const fs = require('fs');
const path = require('path');
const probe = fs.readFileSync(path.join(__dirname, 'probe.js'), 'utf8');
for (const m of ['ds', 'claude']) {
  const src = path.join(__dirname, m, 'index.html');
  if (!fs.existsSync(src)) { console.log(m + ': no index.html'); continue; }
  let s = fs.readFileSync(src, 'utf8');
  s = s.replace(/<\/body>/i, '<script>' + probe + '</script></body>');
  fs.writeFileSync(path.join(__dirname, m, '_probe.html'), s);
  console.log(m + ': probe built, ' + s.length + ' chars');
}
