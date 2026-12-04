#!/usr/bin/env node
// SEG-02 隔离检查器。用法：
//   node docs/redesign/cal/seg.mjs --check <artifact.json> [<artifact.json> ...]
//   node docs/redesign/cal/seg.mjs --selftest
// 规则（18-CAL-PHASE-A §2）：
//   1. 每个产物必须带 segment ∈ {C,V,E} 与 worlds[]。
//   2. 产物 worlds 必须落在该 segment 的登记区间内。
//   3. E 段 sealed：任何 E 段产物 ⇒ FAIL（E 段被用于标定）。
//   4. 同一 world 不得跨段出现（跨产物检查）。
//   5. C 段产物不得使用 pilot 区间之外的 world 当 official 标记（official=true 时 world ≥ official_min_world）。
// exit 0 = PASS，exit 1 = FAIL。

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const REG = JSON.parse(fs.readFileSync(path.join(here, 'seg-registry.json'), 'utf8'));

function parseWorld(id) {
  const m = /^([CVE])-(\d{4,6})$/.exec(id);
  if (!m) return null;
  return { seg: m[1], n: parseInt(m[2], 10) };
}

function inRange(w, seg) {
  if (w.seg !== seg) return false; // 段的字母必须一致（V-0001 不属于 C 段）
  const r = REG.segments[seg];
  if (!r) return false;
  return w.n >= parseInt(r.range[0].slice(2), 10) && w.n <= parseInt(r.range[1].slice(2), 10);
}

export function checkArtifacts(artifacts) {
  const problems = [];
  const seen = new Map(); // world -> segment
  for (const a of artifacts) {
    const name = a.__file || '<memory>';
    const seg = a.segment;
    if (!['C', 'V', 'E'].includes(seg)) {
      problems.push(`${name}: missing/invalid segment (${seg})`);
      continue;
    }
    if (!Array.isArray(a.worlds) || a.worlds.length === 0) {
      problems.push(`${name}: missing/empty worlds[]`);
      continue;
    }
    if (REG.segments[seg].sealed) {
      problems.push(`${name}: segment ${seg} is SEALED but artifact exists (E used for calibration)`);
    }
    for (const id of a.worlds) {
      const w = parseWorld(id);
      if (!w) { problems.push(`${name}: bad world id ${id}`); continue; }
      if (!inRange(w, seg)) {
        problems.push(`${name}: world ${id} outside segment ${seg} range`);
      }
      if (seen.has(id) && seen.get(id) !== seg) {
        problems.push(`${name}: world ${id} used in both ${seen.get(id)} and ${seg}`);
      }
      seen.set(id, seg);
    }
    if (a.official === true) {
      const min = parseInt(REG.official_min_world.slice(2), 10);
      for (const id of a.worlds) {
        const w = parseWorld(id);
        if (w && w.seg === 'C' && w.n < min) {
          problems.push(`${name}: official artifact uses pilot world ${id} (must be >= ${REG.official_min_world})`);
        }
      }
    }
  }
  return problems;
}

// ---------- selftest ----------
function selftest() {
  let pass = 0, fail = 0;
  const ok = (cond, msg) => { if (cond) pass++; else { fail++; console.log('FAIL:', msg); } };
  // 1. 合法
  ok(checkArtifacts([{ __file: 'a', segment: 'C', worlds: ['C-0001', 'C-0002'] }]).length === 0, 'valid C artifact');
  // 2. 越界
  ok(checkArtifacts([{ __file: 'b', segment: 'C', worlds: ['V-0001'] }]).length === 1, 'world outside segment');
  // 3. E 段封存
  ok(checkArtifacts([{ __file: 'c', segment: 'E', worlds: ['E-0001'] }]).some((p) => /SEALED/.test(p)), 'E sealed');
  // 4. 跨段重复
  ok(checkArtifacts([
    { __file: 'd1', segment: 'C', worlds: ['C-0005'] },
    { __file: 'd2', segment: 'V', worlds: ['C-0005'] },
  ]).length >= 1, 'cross-segment duplicate');
  // 5. pilot world 冒充 official
  ok(checkArtifacts([{ __file: 'e', segment: 'C', worlds: ['C-0001'], official: true }])
    .some((p) => /pilot world/.test(p)), 'pilot as official');
  // 6. 坏 world id
  ok(checkArtifacts([{ __file: 'f', segment: 'C', worlds: ['X-0001'] }]).length === 1, 'bad world id');
  // 7. 缺 segment
  ok(checkArtifacts([{ __file: 'g', worlds: ['C-0001'] }]).length === 1, 'missing segment');
  // 8. 空 worlds
  ok(checkArtifacts([{ __file: 'h', segment: 'C', worlds: [] }]).length === 1, 'empty worlds');
  console.log(`SELFTEST ${fail === 0 ? 'PASS' : 'FAIL'} pass=${pass} fail=${fail}`);
  return fail === 0;
}

// ---------- CLI ----------
const args = process.argv.slice(2);
if (args[0] === '--selftest') {
  process.exit(selftest() ? 0 : 1);
}
if (args[0] === '--check') {
  const files = args.slice(1);
  if (files.length === 0) { console.error('no artifacts'); process.exit(1); }
  const arts = files.map((f) => {
    const a = JSON.parse(fs.readFileSync(f, 'utf8'));
    a.__file = f;
    return a;
  });
  const problems = checkArtifacts(arts);
  if (problems.length) {
    for (const p of problems) console.log('SEG-FAIL:', p);
    console.log(`SEG-CHECK FAIL ${problems.length}`);
    process.exit(1);
  }
  console.log(`SEG-CHECK PASS artifacts=${arts.length}`);
  process.exit(0);
}
console.error('usage: seg.mjs --check <artifacts...> | --selftest');
process.exit(2);
