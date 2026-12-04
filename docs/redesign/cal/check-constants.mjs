#!/usr/bin/env node
// AGENTS.md T0 2g 常量对账门。
// 用法：
//   node docs/redesign/cal/check-constants.mjs            # 对账 + 报告 PENDING-ARBITRATION
//   node docs/redesign/cal/check-constants.mjs --strict   # 有 DIVERGENT/PENDING-ARBITRATION ⇒ exit 1
//   node docs/redesign/cal/check-constants.mjs --mutate   # 变异测试：改一个常量必须被检出
// 规则：
//   1. constants.json 里每个 id 的 value 必须与代码常量一致（mismatch ⇒ exit 1）。
//   2. 代码里出现但台账没有的数值 ⇒ exit 1（未登记数值不得进判据）。
//   3. --strict：two_path=DIVERGENT 且 status=PENDING-ARBITRATION ⇒ exit 1（两路冲突未裁定不得跑官方标定）。
//   4. 两路冲突且实现取了更松值 ⇒ 无论是否 strict 都 exit 1（AGENTS 2f）。

import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(here, '../../..');
const LEDGER = path.join(here, 'constants.json');
const CODE = path.join(here, 'cal-stat.mjs');

function loadLedger() {
  return JSON.parse(fs.readFileSync(LEDGER, 'utf8')).constants;
}
function loadCode() {
  return fs.readFileSync(CODE, 'utf8');
}
function loadMaxt() {
  return fs.readFileSync(path.join(here, 'cal-maxt.mjs'), 'utf8');
}
function loadMi() {
  return fs.readFileSync(path.join(here, 'cal-mi.mjs'), 'utf8');
}
function loadFwer() {
  return fs.readFileSync(path.join(here, 'cal-fwer.mjs'), 'utf8');
}

// 从代码里抓顶层常量对象（MI / MAXT / FWER / ALPHA）
function parseCodeConsts(src) {
  const out = {};
  const grab = (name) => {
    const m = new RegExp(`const ${name} = \\{([\\s\\S]*?)\\n\\};`).exec(src);
    return m ? m[1] : null;
  };
  const num = (body, key) => {
    if (!body) return undefined;
    const m = new RegExp(`${key}:\\s*([0-9.eE+-]+)`).exec(body);
    return m ? Number(m[1]) : undefined;
  };
  const arr = (body, key) => {
    if (!body) return undefined;
    const m = new RegExp(`${key}:\\s*\\[([^\\]]*)\\]`).exec(body);
    return m ? m[1].split(',').map((x) => Number(x.trim())) : undefined;
  };
  const mi = grab('MI'), maxt = grab('MAXT'), fwer = grab('FWER');
  out.ALPHA = Number(/const ALPHA = ([0-9.]+)/.exec(src)?.[1]);
  out['CAL-MI-M.H_TOL'] = num(mi, 'H_TOL');
  out['CAL-MI-M.SE_TOL'] = num(mi, 'SE_TOL');
  out['CAL-MI-M.REF_M'] = num(mi, 'REF_M');
  out['CAL-MI-M.N_REP'] = num(mi, 'N_REP');
  out['CAL-MI-M.MIN_REF_GAP'] = num(mi, 'MIN_REF_GAP');
  out['CAL-MI-M.COVER_MIN'] = num(mi, 'COVER_MIN');
  out['CAL-MAXT-R.EPS_Q'] = num(maxt, 'EPS_Q');
  out['CAL-MAXT-R.EPS_P'] = num(maxt, 'EPS_P');
  out['CAL-MAXT-R.R_MAX'] = num(maxt, 'R_MAX');
  out['CAL-MAXT-R.FWER_TOL'] = num(maxt, 'FWER_TOL');
  out['CAL-MAXT-R.POWER_MIN'] = num(maxt, 'POWER_MIN');
  out['CAL-FWER-α.FAM'] = arr(fwer, 'FAM');
  out['CAL-FWER-α.NSIM'] = num(fwer, 'NSIM');
  // cal-mi.mjs 的 PLAN（v4 起 MI 标定由该文件承担）
  const miSrc = loadMi();
  const pnum = (re) => { const m = re.exec(miSrc); return m ? Number(m[1]) : undefined; };
  out['CAL-MI-M.H_TOL'] = pnum(/hHardCap:\s*([0-9.]+)/);
  out['CAL-MI-M.REF_M'] = pnum(/Mmax:\s*([0-9]+)/);
  out['CAL-MI-M.N_REP'] = pnum(/K:\s*([0-9]+),/);
  out['CAL-MI-M.COVER_MARGIN'] = pnum(/coverMargin:\s*([0-9.]+)/);
  out['CAL-MI-M.GAMMA'] = pnum(/gamma:\s*([0-9.]+)/);
  const margin = out['CAL-MI-M.COVER_MARGIN'];
  if (Number.isFinite(margin) && Number.isFinite(out.ALPHA)) {
    out['CAL-MI-M.COVER_MIN'] = 1 - out.ALPHA - margin;
  }
  // cal-fwer.mjs 的 N（--run 的默认值）
  const fwSrc = loadFwer();
  const fnum = (re) => { const m = re.exec(fwSrc); return m ? Number(m[1]) : undefined; };
  out['CAL-FWER-α.NSIM'] = fnum(/N:\s*quick \? 200 : ([0-9]+)/);
  // cal-maxt.mjs 里的常量（v4 起 MAXT 标定由该文件承担）
  const mx = loadMaxt();
  const mnum = (re) => { const m = re.exec(mx); return m ? Number(m[1]) : undefined; };
  out['CAL-MAXT-R.DELTA_MC'] = mnum(/const DELTA_MC = ([0-9.]+)/);
  // R_MIN 是派生值 Math.max(...)；用两个分量复算后比对台账
  const rp = mnum(/const R_P_MIN = Math\.ceil\(\(2 \* ALPHA \* \(1 - 2 \* ALPHA\)\) \/ DELTA_MC \*\* 2\)/);
  const rq = mnum(/const R_Q_MIN = Math\.ceil\(\(Z99 \* Z99 \* ALPHA \* \(1 - ALPHA\)\) \/ DELTA_MC \*\* 2\)/);
  const z99 = mnum(/const Z99 = ([0-9.]+)/);
  const dMc = out['CAL-MAXT-R.DELTA_MC'];
  const a = out.ALPHA;
  if (Number.isFinite(z99) && Number.isFinite(dMc) && Number.isFinite(a)) {
    const pMin = Math.ceil((2 * a * (1 - 2 * a)) / dMc ** 2);
    const qMin = Math.ceil((z99 * z99 * a * (1 - a)) / dMc ** 2);
    out['CAL-MAXT-R.R_MIN'] = Math.max(pMin, qMin);
  }
  return out;
}

function cmp(a, b) {
  if (Array.isArray(a) && Array.isArray(b)) {
    return a.length === b.length && a.every((x, i) => x === b[i]);
  }
  if (typeof a === 'number' && typeof b === 'number') {
    return Math.abs(a - b) < 1e-12;
  }
  return a === b;
}

export function check({ strict = false, mutate = false } = {}) {
  const ledger = loadLedger();
  const code = parseCodeConsts(loadCode());
  const problems = [];
  const pending = [];
  const byId = new Map(ledger.map((c) => [c.id, c]));

  for (const c of ledger) {
    const cv = code[c.id];
    if (cv === undefined) {
      // DEPRECATED 的常量允许不在代码里
      if (c.status !== 'DEPRECATED') problems.push(`${c.id}: 台账有但代码未找到`);
      continue;
    }
    const expected = mutate && c.id === 'CAL-MAXT-R.EPS_P' ? c.value * 2 : c.value; // 变异测试
    if (!cmp(cv, expected)) {
      problems.push(`${c.id}: 代码=${JSON.stringify(cv)} 台账=${JSON.stringify(c.value)}`);
    }
  }
  // 代码里有但台账没有
  for (const id of Object.keys(code)) {
    if (!byId.has(id)) problems.push(`${id}: 代码有但台账未登记（未登记数值不得进判据）`);
  }
  // 两路冲突且实现取松 ⇒ 无条件失败
  for (const c of ledger) {
    if (c.two_path === 'DIVERGENT' && typeof c.stricter_value === 'number' && typeof c.value === 'number') {
      const looser = c.value > c.stricter_value; // 数值越大越松（容差类）
      if (looser && code[c.id] === c.value) {
        problems.push(`${c.id}: 两路冲突，实现取了更松值 ${c.value}（严值为 ${c.stricter_value}）⇒ 违反 AGENTS 2f`);
      }
    }
  }
  // PENDING-ARBITRATION 汇总
  for (const c of ledger) {
    if (c.status === 'PENDING-ARBITRATION') pending.push(`${c.id} (two_path=${c.two_path})`);
  }
  return { problems, pending };
}

// ---------- 2c 的 --params：ADOPTED 基线校验（AGENTS v14） ----------
function gitOk(args) {
  try {
    execFileSync('git', args, { cwd: REPO_ROOT, stdio: 'pipe' });
    return true;
  } catch { return false; }
}
function gitOut(args) {
  try { return execFileSync('git', args, { cwd: REPO_ROOT, encoding: 'utf8' }).trim(); }
  catch { return null; }
}
function checkParams() {
  const problems = [];
  const adoptedPath = path.join(here, 'ADOPTED.json');
  const lockPath = path.join(here, 'constants.lock.json');
  if (!fs.existsSync(adoptedPath)) { problems.push('ADOPTED.json 不存在'); return problems; }
  if (!fs.existsSync(lockPath)) { problems.push('constants.lock.json 不存在'); return problems; }
  const adopted = JSON.parse(fs.readFileSync(adoptedPath, 'utf8'));
  const last = (adopted.adopted || []).at(-1);
  // 空记录 = 尚无采纳（引导阶段合法）；非空则必须通过校验
  if (!last) { return []; }

  // ① ADOPTED.commit 必须是 HEAD 的祖先（无自引用 + 已合入 main）
  if (!gitOk(['merge-base', '--is-ancestor', last.commit, 'HEAD'])) {
    problems.push(`ADOPTED.commit ${last.commit.slice(0, 8)} 不是 HEAD 的祖先（未合入或自引用）`);
  }
  // ② 该 commit 里的 constants.lock.json sha256 必须等于 ADOPTED.lock_sha256
  const lockInCommit = gitOut(['show', `${last.commit}:docs/redesign/cal/constants.lock.json`]);
  if (lockInCommit === null) {
    problems.push(`commit ${last.commit.slice(0, 8)} 里没有 constants.lock.json`);
  } else {
    const sha = crypto.createHash('sha256').update(lockInCommit + '\n').digest('hex');
    // git show 会规范化行尾；用原始 blob 更准
    const raw = (() => {
      try {
        return execFileSync('git', ['cat-file', 'blob', `${last.commit}:docs/redesign/cal/constants.lock.json`], { cwd: REPO_ROOT, stdio: ['pipe','pipe','pipe'] });
      } catch { return null; }
    })();
    const shaRaw = raw ? crypto.createHash('sha256').update(raw).digest('hex') : sha;
    if (shaRaw !== last.lock_sha256) {
      problems.push(`commit 的 lock sha256=${shaRaw.slice(0, 12)} != ADOPTED.lock_sha256=${last.lock_sha256.slice(0, 12)}`);
    }
  }
  // ②b 防绕过（40-LOCK-BUMP §1）：既有 gate 逐项不变、不得删除
  {
    const oldRaw = (() => {
      try { return execFileSync('git', ['cat-file', 'blob', `${last.commit}:docs/redesign/cal/constants.lock.json`], { cwd: REPO_ROOT, stdio: ['pipe','pipe','pipe'] }); }
      catch { return null; }
    })();
    if (oldRaw) {
      const oldLock = JSON.parse(oldRaw.toString('utf8'));
      const newLock = JSON.parse(fs.readFileSync(lockPath, 'utf8'));
      const oldGates = new Map((oldLock.gates || []).map((g) => [g.id, g]));
      const newGates = new Map((newLock.gates || []).map((g) => [g.id, g]));
      // 迁移期：旧 lock 的 class 是「全硬编码 gate」的产物（不携带信息）
      // ⇒ 允许按 constants.json 的 class 重分类，但必须显式列出 GATE-RECLASSIFIED
      const legacy = (oldLock.version || 0) < 3 && (newLock.version || 0) === 3; // 迁移期仅限 v2→v3 一次
      const ledger = JSON.parse(fs.readFileSync(path.join(here, 'constants.json'), 'utf8')).constants;
      const ledgerById = new Map(ledger.map((c) => [c.id, c]));
      for (const [id, og] of oldGates) {
        const ng = newGates.get(id);
        if (!ng) {
          const lc = ledgerById.get(id);
          if (legacy && lc && lc.class === 'diagnostic') {
            problems.push(`GATE-RECLASSIFIED: ${id} 由 gate 改为 diagnostic（迁移期，须人类在 PR 中确认）`);
          } else {
            problems.push(`GATE-REMOVED: 既有 gate ${id} 被删除`);
          }
          continue;
        }
        if (JSON.stringify(og.value) !== JSON.stringify(ng.value)) {
          problems.push(`GATE-CHANGED: ${id} 值 ${JSON.stringify(og.value)} → ${JSON.stringify(ng.value)}（须 bump 并写新 ADOPTED）`);
        }
        if ((og.direction || null) !== (ng.direction || null)) {
          problems.push(`GATE-CHANGED: ${id} direction ${og.direction} → ${ng.direction}`);
        }
      }
      // version 单调性：仅在 gate 集合变化时要求 +1（未变化则允许同版本）
      const gateSetChanged = JSON.stringify((oldLock.gates||[]).map(g=>[g.id,g.value])) !== JSON.stringify((newLock.gates||[]).map(g=>[g.id,g.value]));
      if (gateSetChanged && !(newLock.version > oldLock.version)) {
        problems.push(`LOCK-VERSION: gate 集合变了但 version ${newLock.version} 未大于 ${oldLock.version}`);
      }
    }
  }

  // ③ 当前工作树 lock 必须与 ADOPTED.lock_sha256 一致（防同次改锁）
  const curRaw = fs.readFileSync(lockPath);
  const curSha = crypto.createHash('sha256').update(curRaw).digest('hex');
  if (curSha !== last.lock_sha256) {
    // 区分两种情形（2026-12-04 修正：原实现把「合法的 lock 更新 PR」也判成 TAMPERED）
    //   A. 合法流程：lock 在 PR 里被改 → 合入 → 下一个 PR 写 ADOPTED 指向它
    //      ⇒ 此时 lock 已改但 ADOPTED 尚未更新，属 LOCK-PENDING-ADOPTION（开发态）
    //   B. 篡改：lock 被改且无对应 PR/无后续 ADOPTED
    // 用 git 判定：lock 的改动是否已提交（有 commit）且该 commit 不是 ADOPTED 指向的
    const dirty = gitOut(['status', '--porcelain', '--', 'docs/redesign/cal/constants.lock.json']);
    const committedSinceAdopted = gitOut(['diff', '--name-only', last.commit, 'HEAD', '--', 'docs/redesign/cal/constants.lock.json']);
    const isPending = !!committedSinceAdopted; // 已在某个 commit 里改过（PR 内）
    if (isPending) {
      // 开发态：合法但不可用于官方标定
      problems.push(
        `LOCK-PENDING-ADOPTION: lock 已改（${curSha.slice(0, 12)}）但 ADOPTED 仍指 ${last.commit.slice(0, 8)} 的 lock（${last.lock_sha256.slice(0, 12)}）。` +
        `这是合法流程（lock 更新 PR 待合入/待写新 ADOPTED），但**官方标定须等 ADOPTED 更新后**。`
      );
    } else {
      problems.push(
        `LOCK-TAMPERED: 当前 lock sha256=${curSha.slice(0, 12)} != ADOPTED.lock_sha256=${last.lock_sha256.slice(0, 12)}` +
        `${dirty ? '（工作区已改，未提交）' : ''}`
      );
    }
  }
  return problems;
}

function main() {
  const args = process.argv.slice(2);
  const mutate = args.includes('--mutate');
  const strict = args.includes('--strict');
  const params = args.includes('--params');

  if (params) {
    const p = checkParams();
    if (p.length) {
      for (const x of p) console.log('PARAMS-FAIL:', x);
      console.log(`PARAMS-CHECK FAIL problems=${p.length}`);
      process.exit(1);
    }
    console.log('PARAMS-CHECK PASS');
    process.exit(0);
  }

  const { problems, pending } = check({ strict, mutate });

  if (mutate) {
    const ok = problems.length > 0;
    console.log(ok ? 'MUTATE-DETECTED (对账有效)' : 'MUTATE-NOT-DETECTED (对账无效!)');
    for (const p of problems) console.log('  ', p);
    process.exit(ok ? 0 : 1);
  }

  console.log(`CONSTANTS-CHECK ledger=${loadLedger().length} pendingArbitration=${pending.length}`);
  if (pending.length) {
    console.log('PENDING-ARBITRATION（两路冲突未裁定，官方标定前必须清零）:');
    for (const p of pending) console.log('  -', p);
  }
  if (problems.length) {
    for (const p of problems) console.log('CONSTANTS-FAIL:', p);
    console.log(`CONSTANTS-CHECK FAIL problems=${problems.length}`);
    process.exit(1);
  }
  if (strict && pending.length) {
    console.log(`CONSTANTS-CHECK STRICT-FAIL pending=${pending.length}`);
    process.exit(1);
  }
  console.log('CONSTANTS-CHECK PASS');
  process.exit(0);
}

const isMain = !!process.argv[1] && path.basename(process.argv[1]) === path.basename(fileURLToPath(import.meta.url));
if (isMain) main();
