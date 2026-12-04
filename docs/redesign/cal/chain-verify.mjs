// 验证整条 ADOPTED 链：每条记录必须是下一条的祖先，且 lock 对账
import fs from 'node:fs';
import crypto from 'node:crypto';
import { execFileSync } from 'node:child_process';

const REPO = 'D:/game/game/Life';
const j = JSON.parse(fs.readFileSync(REPO + '/docs/redesign/cal/ADOPTED.json', 'utf8'));
const recs = j.adopted || [];
let fail = 0;
for (let i = 0; i < recs.length; i++) {
  const r = recs[i];
  const ok = (c, m) => { if (!c) { fail++; console.log('FAIL:', m); } else console.log('ok:', m); };
  // ① 该 commit 存在
  try {
    execFileSync('git', ['cat-file', '-e', r.commit + '^{commit}'], { cwd: REPO, stdio: 'pipe' });
    ok(true, `${r.id} commit 存在`);
  } catch { ok(false, `${r.id} commit 不存在`); continue; }
  // ② lock sha 对账
  try {
    const raw = execFileSync('git', ['cat-file', 'blob', r.commit + ':docs/redesign/cal/constants.lock.json'], { cwd: REPO });
    const sha = crypto.createHash('sha256').update(raw).digest('hex');
    ok(sha === r.lock_sha256, `${r.id} lock sha 一致 (${sha.slice(0, 12)})`);
  } catch (e) { ok(false, `${r.id} 无法读 lock: ${e.message.slice(0, 60)}`); }
  // ③ 是下一条的祖先
  if (i + 1 < recs.length) {
    try {
      execFileSync('git', ['merge-base', '--is-ancestor', r.commit, recs[i + 1].commit], { cwd: REPO, stdio: 'pipe' });
      ok(true, `${r.id} 是 ${recs[i + 1].id} 的祖先`);
    } catch { ok(false, `${r.id} 不是 ${recs[i + 1].id} 的祖先`); }
  }
}
// ④ 最后一条是 HEAD 祖先
if (recs.length) {
  try {
    execFileSync('git', ['merge-base', '--is-ancestor', recs.at(-1).commit, 'HEAD'], { cwd: REPO, stdio: 'pipe' });
    console.log('ok: 最后一条是 HEAD 祖先');
  } catch { fail++; console.log('FAIL: 最后一条不是 HEAD 祖先'); }
}
console.log(fail === 0 ? 'CHAIN-VERIFY PASS' : `CHAIN-VERIFY FAIL (${fail})`);
process.exit(fail === 0 ? 0 : 1);
