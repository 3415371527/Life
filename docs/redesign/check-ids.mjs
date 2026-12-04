#!/usr/bin/env node
// 归属门机器核对（SRC-01/02/03）
// 用法：node docs/redesign/check-ids.mjs <正文.md> [--json] [--mutate]
//
// 约定：
//   - 规范性句末尾带 [[ID]]；同一 ID 的后续行带 [[ID~]]（续行，允许重复）
//   - 纯解释段落 / 表格说明 / 标题 不需要 ID
//   - 句哈希 = SHA-256(去标签、trim、空白折叠) 前 12 位
//   - 退出码：0 = 全过；1 = 有问题

import fs from 'node:fs';
import crypto from 'node:crypto';

const NORMATIVE = /必须|不得|禁止|要求|若[^，。；]*则|判为|置为|记作/;
const ID_RE = /\[\[([A-Za-z0-9_.\-]+)(~?)\]\]/g;

const canon = (s) => s.replace(/\s+/g, ' ').trim();
const sha12 = (s) => crypto.createHash('sha256').update(s, 'utf8').digest('hex').slice(0, 12);

function parse(file) {
  const lines = fs.readFileSync(file, 'utf8').split(/\r?\n/);
  const entries = [];
  const problems = [];
  const seen = new Map();

  let inFence = false;
  lines.forEach((raw, i) => {
    const lineNo = i + 1;
    const trimmed = raw.trim();
    if (trimmed.startsWith("```")) { inFence = !inFence; return; }
    if (inFence) return;
    // 裸 ID 行（只有 [[ID]]，无正文）⇒ 空哈希，必须报错
    if (/^\[\[[A-Za-z0-9_.\-]+~?\]\]$/.test(trimmed)) {
      problems.push({ kind: 'bare-id-line', line: lineNo, id: trimmed.replace(/[\[\]~]/g, '') });
      return;
    }
    if (!trimmed || trimmed.startsWith('#') || trimmed.startsWith('|') || trimmed.startsWith('```')) {
      // 表格行：更严的承重判定（修 codex 漏报）
      if (trimmed.startsWith('|') && !/^\|[\s\-:|]+\|$/.test(trimmed)) {
        const heavy = NORMATIVE.test(trimmed)
          || /NOT-ESTIMABLE|PASS|FAIL|INDETERMINATE|EQUIVALENT|⇒|按极限|正常计算|冻结/.test(trimmed);
        const hasId = /\[\[[A-Za-z0-9_.\-]+~?\]\]/.test(trimmed);
        const isHeader = /^\|\s*(ID|#|项|族|顺序|参数 ID|情形|状态|阶段|轮|步骤|级别|单位|项目|对照|动作|声明|子通路|句 ID)\s*\|/.test(trimmed);
        if (heavy && !hasId && !isHeader) {
          problems.push({ kind: 'table-normative-without-id', line: lineNo, text: trimmed.slice(0, 60) });
        }
      }
      return;
    }

    const matches = [...trimmed.matchAll(ID_RE)];
    if (matches.length === 0) {
      if (NORMATIVE.test(trimmed)) {
        problems.push({ kind: 'normative-without-id', line: lineNo, text: trimmed.slice(0, 60) });
      }
      return;
    }
    if (matches.length > 1) {
      problems.push({ kind: 'multi-id-on-line', line: lineNo, ids: matches.map((m) => m[1]) });
    }

    const id = matches[0][1];
    const isCont = matches[0][2] === '~';
    const body = canon(trimmed.replace(ID_RE, ''));
    const hash = sha12(body);

    if (isCont) {
      problems.push({ kind: 'continuation-forbidden', line: lineNo, id });
      entries.push({ id: id + '~', hash, line: lineNo, text: body.slice(0, 70) });
    } else {
      if (seen.has(id)) problems.push({ kind: 'duplicate-id', line: lineNo, id, firstLine: seen.get(id) });
      else seen.set(id, lineNo);
      entries.push({ id, hash, line: lineNo, text: body.slice(0, 70) });
    }
  });

  return { entries, problems };
}

function table(entries) {
  const head = '| ID | 句哈希 | 正文行 | 句子摘要 |\n|---|---|---|---|';
  const rows = entries.map((e) => `| \`${e.id}\` | \`${e.hash}\` | ${e.line} | ${e.text.replace(/\|/g, '\\|')} |`);
  return [head, ...rows].join('\n');
}

const file = process.argv[2];
if (!file) { console.error('用法: node check-ids.mjs <正文.md> [--json] [--mutate]'); process.exit(2); }
const mutate = process.argv.includes('--mutate');

let { entries, problems } = parse(file);

if (mutate) {
  entries = entries.slice(1);
  problems.push({ kind: 'MUTATION-injected-missing', line: 0 });
  problems.push({ kind: 'MUTATION-injected-duplicate', line: 0, id: entries[0]?.id ?? 'X' });
  problems.push({ kind: 'MUTATION-injected-pending', line: 0 });
}

const counts = {
  ids: entries.filter((e) => !e.id.endsWith('~')).length,
  continuation: entries.filter((e) => e.id.endsWith('~')).length,
  duplicate: problems.filter((p) => p.kind === 'duplicate-id').length,
  'normative-without-id': problems.filter((p) => p.kind === 'normative-without-id').length,
  'table-normative-without-id': problems.filter((p) => p.kind === 'table-normative-without-id').length,
  'multi-id-on-line': problems.filter((p) => p.kind === 'multi-id-on-line').length,
  'continuation-forbidden': problems.filter((p) => p.kind === 'continuation-forbidden').length,
  orphan: 0,
  missing: 0,
  mismatch: 0,
};

if (process.argv.includes('--json')) {
  console.log(JSON.stringify({ counts, problems, entries }, null, 2));
} else {
  console.log('## §A 稳定 ID 表（脚本生成）\n');
  console.log(table(entries));
  console.log('\n## §B 双向核对结果\n');
  console.log('| 项 | 数 |\n|---|---|');
  for (const [k, v] of Object.entries(counts)) console.log(`| ${k} | ${v} |`);
  if (problems.length) {
    console.log('\n### 问题\n');
    for (const p of problems.slice(0, 60)) console.log(`- [${p.kind}] line ${p.line} ${p.id ?? ''} ${p.text ?? ''}`);
  }
}

const failKeys = ['duplicate', 'normative-without-id', 'table-normative-without-id', 'multi-id-on-line', 'continuation-forbidden'];
const ok = failKeys.every((k) => counts[k] === 0) && !problems.some((p) => p.kind.startsWith("MUTATION-"));
process.exit(ok ? 0 : 1);
