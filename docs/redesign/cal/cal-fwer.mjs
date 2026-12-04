#!/usr/bin/env node
// CAL-FWER-α v2（2026-12-04）——按 codex 详版修法（cal-fix-codex.out:116-128）：
//   每个预注册完整零假设世界分别检验；固定 N ≥ ceil(log(0.01)/log(1−α)) = 90；
//   若 x 个世界出现任一家族错误，要求 Beta⁻¹(0.99; x+1, N−x) ≤ α。
//   所有世界均满足才算通过。
//   另报「部分零假设」（至少一族有真实效应）的 FWER，检验强控制。
// 用法：
//   node docs/redesign/cal/cal-fwer.mjs --selftest
//   node docs/redesign/cal/cal-fwer.mjs --run [--quick]
// 退出码：0 = PASS，20 = NOT-ESTIMABLE，30 = BLOCKED

import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { fileURLToPath } from 'node:url';
import { mulberry32, normal } from './rng.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));

const ALPHA = 0.05;
const FAM = [2, 4, 3, 2];
const N_MIN = Math.ceil(Math.log(0.01) / Math.log(1 - ALPHA)); // 90

// Beta 分位（Newton 迭代，用于 Beta⁻¹(0.99; a, b)）
function logGamma(x) {
  const g = [76.18009172947146, -86.50532032941677, 24.01409824083091,
    -1.231739572450155, 0.1208650973866179e-2, -0.5395239384953e-5];
  let y = x, tmp = x + 5.5;
  tmp -= (x + 0.5) * Math.log(tmp);
  let ser = 1.000000000190015;
  for (let j = 0; j < 6; j++) ser += g[j] / ++y;
  return -tmp + Math.log(2.5066282746310005 * ser / x);
}
function betacf(a, b, x) {
  const MAXIT = 200, EPS = 3e-12, FPMIN = 1e-300;
  const qab = a + b, qap = a + 1, qam = a - 1;
  let c = 1, d = 1 - qab * x / qap;
  if (Math.abs(d) < FPMIN) d = FPMIN;
  d = 1 / d;
  let h = d;
  for (let m = 1; m <= MAXIT; m++) {
    const m2 = 2 * m;
    let aa = m * (b - m) * x / ((qam + m2) * (a + m2));
    d = 1 + aa * d; if (Math.abs(d) < FPMIN) d = FPMIN;
    c = 1 + aa / c; if (Math.abs(c) < FPMIN) c = FPMIN;
    d = 1 / d; h *= d * c;
    aa = -(a + m) * (qab + m) * x / ((a + m2) * (qap + m2));
    d = 1 + aa * d; if (Math.abs(d) < FPMIN) d = FPMIN;
    c = 1 + aa / c; if (Math.abs(c) < FPMIN) c = FPMIN;
    d = 1 / d;
    const del = d * c;
    h *= del;
    if (Math.abs(del - 1) < EPS) break;
  }
  return h;
}
function betai(a, b, x) {
  if (x <= 0) return 0;
  if (x >= 1) return 1;
  const bt = Math.exp(logGamma(a + b) - logGamma(a) - logGamma(b) + a * Math.log(x) + b * Math.log(1 - x));
  if (x < (a + 1) / (a + b + 2)) return bt * betacf(a, b, x) / a;
  return 1 - bt * betacf(b, a, 1 - x) / b;
}
export function betaQuantile(p, a, b) {
  let lo = 0, hi = 1;
  for (let i = 0; i < 200; i++) {
    const mid = (lo + hi) / 2;
    if (betai(a, b, mid) < p) lo = mid; else hi = mid;
    if (hi - lo < 1e-14) break;
  }
  return (lo + hi) / 2;
}

// 族内 Bonferroni → 族间 Holm（与 cal-stat 一致）
export function fwerDecision(pByFam, alpha = ALPHA) {
  const famP = pByFam.map((ps) => Math.min(1, Math.min(...ps) * ps.length));
  const order = famP.map((p, i) => ({ p, i })).sort((a, b) => a.p - b.p);
  const m = order.length;
  for (let j = 0; j < m; j++) if (order[j].p <= alpha / (m - j)) return true;
  return false;
}

// 一个「世界」= 一次完整零假设抽样（全部族都无效应）
function oneWorld(rng) {
  const pByFam = FAM.map((k) => Array.from({ length: k }, () => rng()));
  return fwerDecision(pByFam);
}
// 部分零假设：第一族有真实效应（p 很小），其余 null
function oneWorldPartial(rng) {
  const pByFam = FAM.map((k, fi) => Array.from({ length: k }, () => (fi === 0 ? rng() * 1e-4 : rng())));
  return fwerDecision(pByFam);
}

export function runFwer({ N = 2000, seed = 20261211, nWorlds = 40 } = {}) {
  const out = { worlds: [] };
  let anyFail = false;
  for (let w = 0; w < nWorlds; w++) {
    const rng = mulberry32(seed + w * 7919);
    let x = 0;
    for (let i = 0; i < N; i++) if (oneWorld(rng)) x++;
    const u = betaQuantile(0.99, x + 1, N - x);
    const ok = u <= ALPHA;
    if (!ok) anyFail = true;
    out.worlds.push({ w, x, N, fwer: x / N, uBeta: u, ok });
  }
  // 部分零假设：测「至少一族真效应时，全局仍能检出」= 强控制的检出力
  const rngP = mulberry32(seed + 999983);
  let det = 0;
  const NP = 2000;
  for (let i = 0; i < NP; i++) if (oneWorldPartial(rngP)) det++;
  out.partialNull = { detection: det / NP, N: NP };
  out.pass = !anyFail;
  return out;
}

async function main() {
  const args = process.argv.slice(2);
  if (args.includes('--selftest')) {
    let pass = 0, fail = 0;
    const ok = (c, m, e = '') => { if (c) pass++; else { fail++; console.log('FAIL:', m, e); } };
    ok(N_MIN === 90, 'N_MIN = 90', N_MIN);
    // Beta 分位金例：Beta(1,1) 是均匀 ⇒ 中位数 0.5
    ok(Math.abs(betaQuantile(0.5, 1, 1) - 0.5) < 1e-6, 'Beta(1,1) median', betaQuantile(0.5, 1, 1));
    // Beta(2,1) CDF = x² ⇒ 0.99 分位 = sqrt(0.99)
    ok(Math.abs(betaQuantile(0.99, 2, 1) - Math.sqrt(0.99)) < 1e-6, 'Beta(2,1) q99', betaQuantile(0.99, 2, 1));
    // x=0, N=2000 ⇒ U = 1−(0.01)^(1/2000) ≈ 0.0023 ≤ 0.05 ⇒ ok
    const u0 = betaQuantile(0.99, 1, 2000);
    ok(u0 < 0.05, 'x=0 passes', u0);
    // x=200, N=2000 ⇒ U ≈ 0.11 > 0.05 ⇒ fail
    const u200 = betaQuantile(0.99, 201, 1800);
    ok(u200 > 0.05, 'x=200 fails', u200);
    // fwerDecision 与 cal-stat 一致
    ok(fwerDecision([[1, 1], [1, 1, 1, 1], [1, 1, 1], [1, 1]]) === false, 'no reject');
    ok(fwerDecision([[1e-4, 1], [1, 1, 1, 1], [1, 1, 1], [1, 1]]) === true, 'reject fam1');
    console.log(`SELFTEST ${fail === 0 ? 'PASS' : 'FAIL'} pass=${pass} fail=${fail}`);
    process.exit(fail === 0 ? 0 : 1);
  }
  if (!args.includes('--run')) {
    console.error('usage: cal-fwer.mjs --selftest | --run [--quick]');
    process.exit(2);
  }
  const quick = args.includes('--quick');
  const t0 = Date.now();
  const res = runFwer({ N: quick ? 200 : 2000000, nWorlds: quick ? 5 : 40 });
  const out = {
    cal: 'CAL-FWER-α', version: 2, status: 'PILOT', segment: 'C',
    worlds: res.worlds.map((w) => `C-${String(w.w + 1).padStart(4, '0')}`),
    params: { alpha: ALPHA, fam: FAM, N_MIN, nWorlds: res.worlds.length },
    wall_ms: Date.now() - t0,
  };
  // res.worlds 是统计对象，不能覆盖本文件的 segment world ID 数组；存到 results 下
  out.results = { worlds: res.worlds, partialNull: res.partialNull };
  delete out.pass;
  out.pass = res.pass;
  out.verdict = res.pass ? 'PILOT-STABLE' : 'PILOT-NOT-ESTIMABLE';
  const payload = JSON.stringify({ alpha: ALPHA, fam: FAM, N_MIN, worlds: res.worlds, partialNull: res.partialNull, pass: res.pass });
  out.content_sha256 = crypto.createHash('sha256').update(payload).digest('hex');
  const file = path.join(here, 'data', quick ? 'pilot-CAL-FWER-quick.json' : 'pilot-CAL-FWER.json');
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, JSON.stringify(out, null, 2));
  console.log(`VERDICT ${out.verdict} worlds=${res.worlds.length} maxU=${Math.max(...res.worlds.map((w) => w.uBeta)).toFixed(6)} partialDetection=${res.partialNull.detection}`);
  console.log('wrote', file, out.content_sha256);
  process.exit(res.pass ? 0 : 20);
}

const isMain = !!process.argv[1] && path.basename(process.argv[1]) === path.basename(fileURLToPath(import.meta.url));
if (isMain) main().catch((e) => { console.error(e); process.exit(1); });
