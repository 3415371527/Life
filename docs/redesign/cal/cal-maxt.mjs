#!/usr/bin/env node
// CAL-MAXT-R 标定（v4，2026-12-04）：
//   判据严格按 codex 详版（cal-fix-codex.out:92-114）：
//     p: MCSE(p) ≤ δ_MC，p∈[α/2,2α] ⇒ R ≥ 2α(1−2α)/δ_MC² = 360001
//     q: 独立零假设流的尾部概率 99% 二项 CI ⊆ [α−δ_MC, α+δ_MC]
//   取严：R* 必须同时满足两条。
//   并行：worker_threads，16 核；每 sim 的 RNG 只由 (baseSeed, simIndex, stream) 决定 ⇒ 逐位可复现。
// 用法：
//   node docs/redesign/cal/cal-maxt.mjs --selftest
//   node docs/redesign/cal/cal-maxt.mjs --run [--nsim 200] [--R 1300000] [--workers 16]
//   node docs/redesign/cal/cal-maxt.mjs --run --quick   # 冒烟（小 R）

import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import os from 'node:os';
import { fileURLToPath } from 'node:url';
import { Worker } from 'node:worker_threads';

const here = path.dirname(fileURLToPath(import.meta.url));
const WORKER = path.join(here, 'maxt-worker.mjs');

const ALPHA = 0.05;
const DELTA_MC = 0.0005;      // codex 详版：δ_MC = α/100
const Z99 = 2.5758293035489004;
const R_P_MIN = Math.ceil((2 * ALPHA * (1 - 2 * ALPHA)) / DELTA_MC ** 2); // 360001
const R_Q_MIN = Math.ceil((Z99 * Z99 * ALPHA * (1 - ALPHA)) / DELTA_MC ** 2); // 1260631
export const R_MIN = Math.max(R_P_MIN, R_Q_MIN);

// 二项 99% 双侧 CI（Wilson）
function binomCI99(x, n) {
  if (!n) return [NaN, NaN];
  const z = Z99, p = x / n, den = 1 + z * z / n;
  const c = (p + z * z / (2 * n)) / den;
  const h = z * Math.sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / den;
  return [Math.max(0, c - h), Math.min(1, c + h)];
}

// 并行跑 nsim 个 sim；结果按 simIndex 回填，与调度顺序无关。
async function runParallel({ nsim, R, workers, K = 4, C = 16, NI = 4, rho = 0.5, delta = 1.0, baseSeed = 20261205, onProgress }) {
  const results = new Array(nsim);
  let next = 0, done = 0;
  const wks = [];
  const mkWorker = () => new Worker(WORKER);
  const dispatch = (w) => {
    if (next >= nsim) { w.postMessage({ type: 'exit' }); return; }
    const simIndex = next++;
    w.postMessage({ type: 'run', payload: { simIndex, baseSeed, R, K, C, NI, rho, delta } });
  };
  return new Promise((resolve, reject) => {
    let failed = false;
    for (let i = 0; i < Math.min(workers, nsim); i++) {
      const w = mkWorker();
      wks.push(w);
      w.on('message', (m) => {
        if (m.type === 'result') {
          results[m.simIndex] = m.result;
          done++;
          if (onProgress) onProgress(done, nsim);
          dispatch(w);
          if (done === nsim) {
            for (const x of wks) x.postMessage({ type: 'exit' });
            resolve(results);
          }
        }
      });
      w.on('error', (e) => { if (!failed) { failed = true; reject(e); } });
      dispatch(w);
    }
  });
}

function summarize(results, { R, nsim }) {
  const qs = results.map((r) => r.qhat).filter(Number.isFinite);
  const qBar = qs.reduce((a, b) => a + b, 0) / qs.length;
  // 尾部概率：每个 sim 用自己的 q̂ 在独立流上数 exceed
  const tails = results.map((r) => r.tailExceed / r.tailDraws);
  const tailBar = tails.reduce((a, b) => a + b, 0) / tails.length;
  // 合并所有 sim 的 exceed 与 draws（等价于总体尾部率）
  const totExceed = results.reduce((a, r) => a + r.tailExceed, 0);
  const totDraws = results.reduce((a, r) => a + r.tailDraws, 0);
  const ciPooled = binomCI99(totExceed, totDraws);
  const pNullRej = results.filter((r) => r.pNull <= ALPHA).length / nsim;
  const pAltRej = results.filter((r) => r.pAlt <= ALPHA).length / nsim;
  const degRate = results.reduce((a, r) => a + r.degenerate, 0) / (totDraws * 3);
  // 判据（codex 详版）
  const pCriterion = Math.sqrt(0.25 / R) <= DELTA_MC; // p MCSE 上界
  const qCriterion = ciPooled[0] >= ALPHA - DELTA_MC && ciPooled[1] <= ALPHA + DELTA_MC;
  const fwerOk = pNullRej <= ALPHA + 2 * Math.sqrt(ALPHA * (1 - ALPHA) / nsim);
  return {
    R, nsim, qBar, tailBar, tailPooled: totExceed / totDraws, ci99: ciPooled,
    pNullRej, pAltRej, degRate, pCriterion, qCriterion, fwerOk,
    pass: pCriterion && qCriterion && fwerOk && degRate <= 0.05,
  };
}

async function main() {
  const args = process.argv.slice(2);
  if (args.includes('--selftest')) {
    let pass = 0, fail = 0;
    const ok = (c, m, e = '') => { if (c) pass++; else { fail++; console.log('FAIL:', m, e); } };
    ok(R_P_MIN === 360001, 'R_P_MIN', R_P_MIN);
    ok(R_Q_MIN === 1260631, 'R_Q_MIN', R_Q_MIN);
    ok(R_MIN === 1260631, 'R_MIN 取严', R_MIN);
    const ci = binomCI99(5, 100);
    ok(ci[0] < 0.05 && ci[1] > 0.05, 'binomCI99 contains');
    const ci0 = binomCI99(0, 1260631);
    // Wilson 在 x=0 给出 ~4e-22 的正下界（浮点），语义上应为 0；只要求 ≤ 1e-12
    ok(ci0[0] <= 1e-12 && ci0[1] > 0, 'binomCI99 zero', JSON.stringify(ci0));
    // 确定性：同一 simIndex 两次结果逐位相同
    const { runOneSim } = await import('./maxt-worker.mjs');
    const a = runOneSim({ simIndex: 7, baseSeed: 42, R: 2000, K: 4, C: 8, NI: 4, rho: 0.5, delta: 1 });
    const b = runOneSim({ simIndex: 7, baseSeed: 42, R: 2000, K: 4, C: 8, NI: 4, rho: 0.5, delta: 1 });
    ok(JSON.stringify(a) === JSON.stringify(b), 'runOneSim deterministic');
    // 不同 simIndex ⇒ 不同结果
    const c = runOneSim({ simIndex: 8, baseSeed: 42, R: 2000, K: 4, C: 8, NI: 4, rho: 0.5, delta: 1 });
    ok(JSON.stringify(a) !== JSON.stringify(c), 'runOneSim simIndex varies');
    console.log(`SELFTEST ${fail === 0 ? 'PASS' : 'FAIL'} pass=${pass} fail=${fail}`);
    process.exit(fail === 0 ? 0 : 1);
  }
  if (!args.includes('--run')) {
    console.error('usage: cal-maxt.mjs --selftest | --run [--nsim N] [--R R] [--workers W] [--quick]');
    process.exit(2);
  }
  const quick = args.includes('--quick');
  const get = (k, d) => { const i = args.indexOf(k); return i >= 0 ? Number(args[i + 1]) : d; };
  const nsim = get('--nsim', quick ? 20 : 200);
  const R = get('--R', quick ? 10000 : R_MIN);
  const workers = get('--workers', Math.max(1, os.cpus().length - 1));
  const t0 = Date.now();
  console.log(`CAL-MAXT-R run: nsim=${nsim} R=${R} workers=${workers} DELTA_MC=${DELTA_MC} R_MIN=${R_MIN}`);
  const results = await runParallel({
    nsim, R, workers,
    onProgress: (d, n) => { if (d % Math.max(1, Math.floor(n / 10)) === 0) console.log(`  progress ${d}/${n}`); },
  });
  const sum = summarize(results, { R, nsim });
  sum.wall_ms = Date.now() - t0;
  sum.protocol = { ALPHA, DELTA_MC, R_MIN, Z99 };
  sum.verdict = R < R_MIN ? 'PILOT-NOT-ESTIMABLE(below-R_MIN)'
    : (sum.pass ? 'PILOT-STABLE' : 'PILOT-NOT-ESTIMABLE');
  const out = {
    cal: 'CAL-MAXT-R', status: 'PILOT', segment: 'C',
    worlds: Array.from({ length: Math.min(nsim * 3, 9999) }, (_, i) => `C-${String(i + 1).padStart(4, '0')}`),
    params: { nsim, R, workers, K: 4, C: 16, NI: 4, rho: 0.5, delta: 1.0, baseSeed: 20261205 },
    summary: sum, results,
  };
  // content hash 只覆盖可复现部分（不含 wall_ms）
  const payload = JSON.stringify({ cal: out.cal, params: out.params, summary: { ...sum, wall_ms: undefined }, results: results.map((r) => [r.simIndex, r.qhat, r.tailExceed, r.pNull, r.pAlt, r.degenerate]) });
  out.content_sha256 = crypto.createHash('sha256').update(payload).digest('hex');
  const file = path.join(here, 'data', quick ? 'pilot-CAL-MAXT-R-quick.json' : 'pilot-CAL-MAXT-R.json');
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, JSON.stringify(out, null, 2));
  console.log('SUMMARY', JSON.stringify(sum));
  console.log('wrote', file, out.content_sha256);
  process.exit(0);
}

const isMain = !!process.argv[1] && path.basename(process.argv[1]) === path.basename(fileURLToPath(import.meta.url));
if (isMain) main().catch((e) => { console.error(e); process.exit(1); });
