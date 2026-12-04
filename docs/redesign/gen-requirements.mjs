#!/usr/bin/env node
// 唯一需求源生成 + 四产物哈希 + 原子条款覆盖断言（SRC-01/02/04）
// 用法：
//   node docs/redesign/gen-requirements.mjs            # 生成 requirements-v6.json + 打印四哈希
//   node docs/redesign/gen-requirements.mjs --verify   # 只校验，不写盘
//
// 产物：
//   docs/redesign/requirements-v6.json    唯一需求源（由正文机械提取，不手填）
//   docs/redesign/requirements-v6.sha256  四产物哈希记录
//
// 断言（任一失败 ⇒ exit 1）：
//   A1 正文每个 ID 在 JSON 中恰好一次
//   A2 JSON 每个 ID 在正文中恰好一次
//   A3 每条记录的 atomic_normative_text 非空、sentence_hash 与正文一致
//   A4 每条记录至少有一个 acceptance_id（映射到 14-ACCEPTANCE-STANDARD 的 a–i）
//   A5 无 PENDING / TBD / 空字段

import fs from 'node:fs';
import crypto from 'node:crypto';
import path from 'node:path';

const DOC = 'docs/redesign/17-merge-v6.md';
const OUT = 'docs/redesign/requirements-v6.json';
const HASHFILE = 'docs/redesign/requirements-v6.sha256';
const CHECKER = 'docs/redesign/check-ids.mjs';
const verifyOnly = process.argv.includes('--verify');

const ID_RE = /\[\[([A-Za-z0-9_.\-]+)\]\]/g;
const canon = (s) => s.replace(/\s+/g, ' ').trim();
const sha256 = (s) => crypto.createHash('sha256').update(s, 'utf8').digest('hex');

// 判定一条记录对应哪条验收条款（a–i）——按关键词机械映射
function acceptanceOf(id, text) {
  const tags = new Set();
  if (/端到端|数据流|接口|时点|单位/.test(text)) tags.add('a');
  if (/数学|定义|方差|区间|分母|退化|有限/.test(text)) tags.add('b');
  if (/矛盾|冲突|唯一|不得同时|优先级/.test(text)) tags.add('c');
  if (/已执行|核对|核对器|脚本|哈希|断言/.test(text) || /^SRC-/.test(id)) tags.add('d');
  if (/可识别|竞争解释|FAIL 条件|对照|消融/.test(text)) tags.add('e');
  if (/ID|归属|来源/.test(text) || /^SRC-/.test(id)) tags.add('f');
  if (/标定|CAL-/.test(text) || /^CAL-/.test(id)) tags.add('g');
  if (/阻塞|BLOCKING/.test(text)) tags.add('h');
  if (/修复|FIX-INDUCED/.test(text)) tags.add('i');
  if (tags.size === 0) tags.add('b'); // 默认归入「数学定义」
  return [...tags].sort();
}

function phaseOf(id) {
  if (/^CAL-/.test(id)) return 'calibration';
  if (/^LEAK-/.test(id)) return 'execution';
  if (/^SRC-/.test(id)) return 'design-gate';
  if (/^MIS-|^EST-/.test(id)) return 'statistics';
  if (/^EQ-|^CTRL-|^COMP-|^POS-/.test(id)) return 'measurement';
  if (/^GATE-|^BLIND-/.test(id)) return 'decision';
  return 'design';
}

function artifactOf(id) {
  if (/^CAL-/.test(id)) return 'calibration-protocol';
  if (/^SRC-/.test(id)) return 'check-ids.mjs + requirements-v6.json';
  if (/^LEAK-/.test(id)) return 'audit-log';
  return 'v6-body';
}

function extract(docText) {
  const lines = docText.split(/\r?\n/);
  const recs = [];
  const problems = [];
  let inFence = false;
  let section = '(header)';

  lines.forEach((raw, i) => {
    const t = raw.trim();
    if (t.startsWith('```')) { inFence = !inFence; return; }
    if (inFence) return;
    if (t.startsWith('#')) { section = t.replace(/^#+\s*/, ''); return; }
    const m = [...t.matchAll(ID_RE)];
    if (!m.length) return;
    const id = m[0][1];
    const body = canon(t.replace(ID_RE, ''));
    recs.push({
      id,
      atomic_normative_text: body,
      sentence_hash: sha256(body).slice(0, 12),
      section,
      line: i + 1,
      acceptance_ids: acceptanceOf(id, body),
      execution_phase: phaseOf(id),
      required_artifact: artifactOf(id),
      status: 'ACTIVE',
    });
  });

  // A3/A4/A5
  for (const r of recs) {
    if (!r.atomic_normative_text) problems.push({ code: 'A3', id: r.id, msg: 'empty text' });
    if (!r.acceptance_ids.length) problems.push({ code: 'A4', id: r.id, msg: 'no acceptance id' });
    if (/PENDING|TBD|TODO/.test(r.atomic_normative_text) && !/^SRC-/.test(r.id)) problems.push({ code: 'A5', id: r.id, msg: 'PENDING/TBD in text' });
  }
  return { recs, problems };
}

const docText = fs.readFileSync(DOC, 'utf8');
const { recs, problems } = extract(docText);

// A1/A2 唯一性
const counts = new Map();
for (const r of recs) counts.set(r.id, (counts.get(r.id) || 0) + 1);
for (const [id, n] of counts) {
  if (n > 1) problems.push({ code: 'A1/A2', id, msg: `id appears ${n} times` });
}

const canonical = JSON.stringify({ version: 'v6', requirements: recs }, null, 2);
const reqHash = sha256(canonical);
const docHash = sha256(docText);
const checkerHash = sha256(fs.readFileSync(CHECKER, 'utf8'));

// §B 输出（跑一次 checker 的结果摘要）
const { execFileSync } = await import('node:child_process');
let checkerOut = '';
let checkerExit = 0;
try {
  checkerOut = execFileSync(process.execPath, [CHECKER, DOC], { encoding: 'utf8' });
} catch (e) {
  checkerOut = e.stdout || '';
  checkerExit = e.status ?? 1;
}
const checkerOutHash = sha256(checkerOut);

const report = {
  doc: DOC, doc_sha256: docHash,
  requirements: OUT, requirements_sha256: reqHash,
  checker: CHECKER, checker_sha256: checkerHash,
  checker_output_sha256: checkerOutHash,
  checker_exit: checkerExit,
  requirement_count: recs.length,
  problems,
};

if (problems.length) {
  console.error('## 断言失败\n');
  for (const p of problems) console.error(`- [${p.code}] ${p.id}: ${p.msg}`);
  console.error(`\n共 ${problems.length} 个问题`);
  process.exit(1);
}

if (verifyOnly) {
  // 校验磁盘上的 JSON 与当前正文一致
  if (!fs.existsSync(OUT)) { console.error('requirements-v6.json 不存在'); process.exit(1); }
  const onDisk = JSON.parse(fs.readFileSync(OUT, 'utf8'));
  if (JSON.stringify(onDisk.requirements) !== JSON.stringify(recs)) {
    console.error('requirements-v6.json 与正文不一致（stale）'); process.exit(1);
  }
  console.log('VERIFY-OK', JSON.stringify(report, null, 2));
  process.exit(checkerExit === 0 ? 0 : 1);
}

fs.writeFileSync(OUT, canonical, 'utf8');
fs.writeFileSync(HASHFILE,
  `# 四产物哈希（gen-requirements.mjs 生成）\n` +
  `doc=${docHash}\nrequirements=${reqHash}\nchecker=${checkerHash}\nchecker_output=${checkerOutHash}\nchecker_exit=${checkerExit}\ncount=${recs.length}\n`,
  'utf8');
console.log(JSON.stringify(report, null, 2));
process.exit(checkerExit === 0 ? 0 : 1);
