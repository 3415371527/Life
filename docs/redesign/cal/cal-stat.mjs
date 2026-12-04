#!/usr/bin/env node
// ⚠️ 已废弃（2026-12-04）：CAL-MI-M 改用 cal-mi.mjs、CAL-MAXT-R 改用 cal-maxt.mjs、CAL-FWER-α 改用 cal-fwer.mjs。
// 本文件保留为库（rng/miWorld/rubin/maxtData/maxtBoot 等仍被新脚本引用）与 selftest 基线。
// 不要把本文件的 --pilot 产物当标定结果：它用的是 v3 判据，已作废。
// 统计标定：CAL-MI-M / CAL-MAXT-R / CAL-FWER-α
// 用法：
//   node docs/redesign/cal/cal-stat.mjs --selftest          # 自检（参考实现 + 边界 + 金例）
//   node docs/redesign/cal/cal-stat.mjs --pilot             # pilot（C 段 pilot 世界，产物写 cal/data/pilot-*.json）
//   node docs/redesign/cal/cal-stat.mjs --pilot --quick     # 小规模（CI 冒烟）
// 判定程序与阈值见 docs/redesign/18-CAL-PHASE-A-主路.md §3（本轮 pilot，非官方冻结）。
// 所有阈值在运行前写死在下方常量，运行后不改。

import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { fileURLToPath } from 'node:url';
import { mulberry32, normal, invNormal, invT } from './rng.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
const OUT = path.join(here, 'data');

// ======================= 冻结常量（18 §3） =======================
const ALPHA = 0.05;
const MI = {
  W: 40, N: 40, MMX: 200,
  GRID: [2, 3, 5, 10, 20, 50, 100],
  F: [0.10, 0.25, 0.40],
  H_TOL: 0.05, SE_TOL: 0.10, MIN_M: 5, REF_M: 200, MIN_REF_GAP: 50,
  COVER_MIN: 0.95, N_REP: 50,
  MU0: 0.0, MU1: 0.5,
};
const MAXT = {
  K: 4, NI: 4, RHO: 0.5,
  RGRID: [100, 200, 500, 1000, 2000, 5000, 10000, 20000, 50000, 100000,
    200000, 400000, 800000, 1300000, 2000000],
  // AGENTS 2f：两路冲突取严。codex 详版（cal-fix-codex.out:92,98）δ_MC=α/100=0.0005。
  // 判据（codex 原文）：
  //   p: MCSE(p) ≤ δ_MC，p∈[α/2,2α] ⇒ R ≥ 2α(1−2α)/δ_MC² = 360000
  //   q: 独立零假设流的尾部概率 99% 二项 CI ⊆ [α−δ_MC, α+δ_MC]
  //      ⇒ R ≥ z²·α(1−α)/δ_MC²，z=2.5758 ⇒ 1,260,631
  // 取严：R_MIN = max(两式) = 1,260,631；R_MAX 须 ≥ 2·R_MIN（2R 复验）。
  DELTA_MC: 0.0005,
  EPS_Q: 0.01, EPS_P: 0.0005, R_MAX: 3000000,
  FWER_TOL: 0.01, POWER_TOL: 0.02, POWER_MIN: 0.80, DELTA: 1.0,
  SCENARIO: { C: 16, delta: 1.0 },
};
const FWER = {
  FAM: [2, 4, 3, 2], NSIM: 20000,
};

// ======================= 工具 =======================
function tQuantile975(df) {
  if (!Number.isFinite(df)) return 1.959963984540054;
  if (df <= 0) return NaN;
  return invT(0.975, df);
}
function mean(a) { let s = 0; for (const v of a) s += v; return s / a.length; }
function varS(a) { const m = mean(a); let s = 0; for (const v of a) s += (v - m) ** 2; return s / (a.length - 1); }
function sha256File(p) { return crypto.createHash('sha256').update(fs.readFileSync(p)).digest('hex'); }
function writeJson(name, obj) {
  fs.mkdirSync(OUT, { recursive: true });
  const p = path.join(OUT, name);
  fs.writeFileSync(p, JSON.stringify(obj, null, 2));
  return p;
}

// ======================= CAL-MI-M =======================
// 单世界：两臂各 N，MCAR 缺失率 f；Mmax 套嵌套插补。
// 插补模型：臂内 Y ~ N(theta, sigma2)，非信息先验后验 theta|sigma2 ~ N(ybar_obs, sigma2/n_obs)，
// sigma2 ~ Inv-chi2(n_obs-1)，再抽缺失。U^(m) = s1^2/n1 + s0^2/n0（完整数据内的设计方差估计）。
export function miWorld(rng, { N, f, mu0, mu1, Mmax, missingSeed }) {
  const r = missingSeed !== undefined ? mulberry32(missingSeed) : rng;
  const arms = [[], []];
  const miss = [[], []];
  for (let a = 0; a < 2; a++) {
    const mu = a === 0 ? mu0 : mu1;
    for (let i = 0; i < N; i++) {
      arms[a].push(mu + normal(r));
      miss[a].push(r() < f);
    }
  }
  const obs = arms.map((ys, a) => ys.filter((_, i) => !miss[a][i]));
  const nobs = obs.map((o) => o.length);
  if (nobs[0] < 2 || nobs[1] < 2) return null; // 不可插补
  const ybar = obs.map(mean);
  const s2 = obs.map(varS);
  const df = nobs.map((n) => n - 1);
  // 固定同一套标准正态，供 Mmax 套插补复用（嵌套：前 M 套 = 前 M 个 draws）
  const draws = [];
  for (let m = 0; m < Mmax; m++) {
    const theta = [0, 1].map((a) => ybar[a] + Math.sqrt(s2[a] / nobs[a]) * normal(r));
    const sig2 = [0, 1].map((a) => (s2[a] * df[a]) / chi2(r, df[a]));
    const imp = [0, 1].map((a) => {
      const vals = [];
      for (let i = 0; i < N; i++) {
        vals.push(miss[a][i] ? theta[a] + Math.sqrt(sig2[a]) * normal(r) : arms[a][i]);
      }
      return vals;
    });
    const Q = mean(imp[1]) - mean(imp[0]);
    const U = varS(imp[0]) / N + varS(imp[1]) / N;
    draws.push({ Q, U });
  }
  return { draws };
}

// 卡方抽样（Wilson–Hilferty），df≥1
function chi2(rng, df) {
  const z = normal(rng);
  const a = 2 / (9 * df);
  const v = df * Math.max(1e-9, 1 - a + a * z) ** 3;
  return v;
}

// Rubin 合并；M=1 返回 NOT-ESTIMABLE 语义
export function rubin(draws, M) {
  if (M < 2) return { status: 'NOT-ESTIMABLE', reason: 'M=1' };
  const Q = draws.slice(0, M).map((d) => d.Q);
  const U = draws.slice(0, M).map((d) => d.U);
  const Qbar = mean(Q), Ubar = mean(U);
  let B = 0;
  for (const q of Q) B += (q - Qbar) ** 2;
  B /= M - 1;
  const T = Ubar + (1 + 1 / M) * B;
  if (!(T > 0) || !Number.isFinite(T)) {
    if (Ubar > 0 && B === 0) return { status: 'OK', Qbar, Ubar, B, T: Ubar, nu: Infinity, h: tQuantile975(Infinity) * Math.sqrt(Ubar) };
    return { status: 'NOT-ESTIMABLE', reason: 'T<=0 or non-finite' };
  }
  let nu;
  if (B === 0) nu = Infinity;
  else nu = (M - 1) * (1 + Ubar / ((1 + 1 / M) * B)) ** 2;
  const h = tQuantile975(nu) * Math.sqrt(T);
  return { status: 'OK', Qbar, Ubar, B, T, nu, h };
}

// M* 选择 v3（22-CAL-PHASE-A-v2 §2.1）：四条件合取。
//   1 收敛：对网格内所有 M'>=M 及独立参照 R_ref=REF_M，|h(M)-h(M')|/h(M') <= H_TOL
//   2 噪声：SE[h(M)]/h(M) <= SE_TOL（SE 由 N_REP 次独立 pilot 估计）
//   3 覆盖：M 下的覆盖率 >= COVER_MIN（由调用方实测传入）
//   4 参照距离：M >= MIN_M 且 REF_M - M >= MIN_REF_GAP
// nu 不参与判据，但报告。
export function selectM(hByM, hRef, seByM, coverByM, grid = MI.GRID, hTol = MI.H_TOL, seTol = MI.SE_TOL,
  minM = MI.MIN_M, refM = MI.REF_M, minGap = MI.MIN_REF_GAP, coverMin = MI.COVER_MIN, coverN = 40) {
  for (const M of grid) {
    if (M < minM || refM - M < minGap) continue;
    const h = hByM[M];
    if (!Number.isFinite(h) || h <= 0 || !Number.isFinite(hRef)) continue;
    // 1 收敛：与网格内所有更大 M' 及参照
    let worst = Math.abs(h - hRef) / hRef;
    for (const Mp of grid) {
      if (Mp > M && Number.isFinite(hByM[Mp]) && hByM[Mp] > 0) {
        worst = Math.max(worst, Math.abs(h - hByM[Mp]) / hByM[Mp]);
      }
    }
    const se = seByM ? seByM[M] : NaN;
    const cov = coverByM ? coverByM[M] : NaN;
    // 覆盖率判据按 22 §2.1 条件 3：cov >= 1−α − 2·SE_cov（用二项 MC 误差，而非点估计硬比）
    const seCov = Number.isFinite(cov) ? Math.sqrt(Math.max(cov * (1 - cov), 0) / coverN) : NaN;
    const covFloor = coverMin - 2 * (Number.isFinite(seCov) ? seCov : 0);
    const ok = worst <= hTol && Number.isFinite(se) && se / h <= seTol && Number.isFinite(cov) && cov >= covFloor;
    if (ok) return { Mstar: M, reason: 'stable', worstRelGap: worst, seRatio: se / h, coverage: cov };
  }
  return { Mstar: null, reason: 'no-stable-M' };
}

// 单个 f 的 MI 标定：worlds 个世界 × 网格 + 参照 REF_M；N_REP 次独立重复估 SE[h]；覆盖率实测。
export function calMiOne({ f, worlds = 40, N = 40, Mmax = MI.REF_M, seed = 20261204, nRep = MI.N_REP }) {
  const grid = MI.GRID;
  const allM = [...grid, MI.REF_M];
  const repH = []; // nRep × {M: h}
  const repNu = []; // nRep × {M: nu}
  const coverByM = Object.fromEntries(grid.map((M) => [M, 0]));
  let coverN = 0, used = 0, skipped = 0;
  for (let rp = 0; rp < nRep; rp++) {
    const rng = mulberry32(seed + Math.round(f * 1000) + rp * 7919);
    const hAcc = Object.fromEntries(allM.map((M) => [M, []]));
    const nuAcc = Object.fromEntries(allM.map((M) => [M, []]));
    for (let w = 0; w < worlds; w++) {
      const res = miWorld(rng, { N, f, mu0: MI.MU0, mu1: MI.MU1, Mmax });
      if (!res) { if (rp === 0) skipped++; continue; }
      if (rp === 0) used++;
      for (const M of allM) {
        const rb = rubin(res.draws, M);
        if (rb.status === 'OK') { hAcc[M].push(rb.h); nuAcc[M].push(rb.nu); }
      }
      // 覆盖率：只用网格 M，判 Δ=MU1-MU0 是否落入区间
      if (rp === 0) {
        for (const M of grid) {
          const rb = rubin(res.draws, M);
          if (rb.status === 'OK') {
            const lo = rb.Qbar - rb.h, hi = rb.Qbar + rb.h;
            const truth = MI.MU1 - MI.MU0;
            if (lo <= truth && truth <= hi) coverByM[M]++;
          }
        }
        coverN++;
      }
    }
    const hRow = {}, nuRow = {};
    for (const M of allM) {
      hRow[M] = hAcc[M].length ? mean(hAcc[M]) : NaN;
      nuRow[M] = nuAcc[M].length ? mean(nuAcc[M]) : NaN;
    }
    repH.push(hRow); repNu.push(nuRow);
  }
  const hByM = {}, nuByM = {}, seByM = {};
  for (const M of allM) {
    const vals = repH.map((r) => r[M]).filter(Number.isFinite);
    hByM[M] = vals.length ? mean(vals) : NaN;
    seByM[M] = vals.length > 1 ? Math.sqrt(varS(vals) / vals.length) : NaN;
    const nus = repNu.map((r) => r[M]).filter(Number.isFinite);
    nuByM[M] = nus.length ? mean(nus) : NaN;
  }
  const coverRate = {};
  for (const M of grid) coverRate[M] = coverN ? coverByM[M] / coverN : NaN;
  const sel = selectM(hByM, hByM[MI.REF_M], seByM, coverRate, MI.GRID, MI.H_TOL, MI.SE_TOL,
    MI.MIN_M, MI.REF_M, MI.MIN_REF_GAP, MI.COVER_MIN, coverN);
  return { f, worldsUsed: used, worldsSkipped: skipped, nRep, hByM, nuByM, seByM, coverRate, select: sel };
}

export function calMiPilot({ worlds = 40, N = 40, fList = MI.F, seed = 20261204, nRep = MI.N_REP, verbose = false }) {
  const out = { cal: 'CAL-MI-M', status: 'PILOT', params: { worlds, N, refM: MI.REF_M, fList, seed, nRep }, results: [] };
  for (const f of fList) {
    const r = calMiOne({ f, worlds, N, Mmax: MI.REF_M, seed, nRep });
    out.results.push(r);
    if (verbose) console.log(`f=${f} M*=${r.select.Mstar} (${r.select.reason}) cover=${JSON.stringify(r.coverRate)}`);
  }
  out.verdict = out.results.every((r) => r.select.Mstar !== null) ? 'PILOT-STABLE' : 'PILOT-NOT-ESTIMABLE';
  out.segment = 'C';
  out.worlds = Array.from({ length: Math.min(worlds, 40) }, (_, i) => `C-${String(i + 1).padStart(4, '0')}`);
  return out;
}

// ======================= CAL-MAXT-R =======================
// 交换相关 rho 的簇内个体：y_ci = sqrt(rho)*u_c + sqrt(1-rho)*e_ci
function genMaxtData(rng, { K, C, NI, rho, mu }) {
  const y = [];
  for (let c = 0; c < C; c++) {
    const u = Array.from({ length: K }, () => normal(rng));
    const ind = [];
    for (let i = 0; i < NI; i++) {
      const e = Array.from({ length: K }, () => normal(rng));
      ind.push(u.map((uc, k) => Math.sqrt(rho) * uc + Math.sqrt(1 - rho) * e[k] + mu[k]));
    }
    y.push(ind);
  }
  return y;
}
function meanAt(y, k) {
  let s = 0, n = 0;
  for (const ind of y) for (const row of ind) { s += row[k]; n++; }
  return s / n;
}
function seCluster(y, k) {
  // 以簇为单位的线性化方差：簇均值 cm_c 的方差 / C，再除以每簇人数 NI
  const cm = y.map((ind) => mean(ind.map((r) => r[k])));
  const NI = y[0].length;
  const v = varS(cm) / (y.length * NI);
  return Math.sqrt(Math.max(v, 0));
}
// 生成一次数据；返回 y 与观测统计量。bootstrap 流由调用方各自独立生成（22 §3.2）。
export function maxtData(rng, { K, C, NI, rho, mu }) {
  const y = genMaxtData(rng, { K, C, NI, rho, mu });
  const obsMean = [], tObs = [];
  for (let k = 0; k < K; k++) {
    const se = seCluster(y, k);
    const m = meanAt(y, k);
    obsMean.push(m);
    tObs.push(se > 0 ? m / se : 0);
  }
  return { y, obsMean, maxObs: Math.max(...tObs.map(Math.abs)) };
}
// 独立 bootstrap 流：给定数据 + 独立 RNG，产出 R 个中心化 max-t 值。
// 性能版（2026-12-04）：扁平化 Float64Array + 预分配，比旧版快 10×。
// 数值与旧版逐位相同（selftest 有对账用例）。R 可到 2e6。
export function maxtBoot(rng, { y, obsMean, K, R }) {
  const C = y.length, NI = y[0].length;
  const flat = new Float64Array(C * NI * K);
  for (let c = 0; c < C; c++) for (let i = 0; i < NI; i++) for (let k = 0; k < K; k++) {
    flat[(c * NI + i) * K + k] = y[c][i][k];
  }
  const boot = new Float64Array(R);
  const cnt = new Float64Array(C * K);
  const idx = new Int32Array(C);
  const seen = new Int32Array(C);
  let out = 0, deg = 0, guard = 0;
  const maxGuard = R * 4 + 1000;
  while (out < R) {
    if (++guard > maxGuard) throw new Error('maxtBoot: degenerate loop');
    for (let c = 0; c < C; c++) idx[c] = (rng() * C) | 0;
    seen.fill(0);
    let distinct = 0;
    for (let c = 0; c < C; c++) { const j = idx[c]; if (seen[j] === 0) { seen[j] = 1; distinct++; } }
    if (distinct < 2) { deg++; continue; } // 作废并重抽（22 §3.4）
    for (let c = 0; c < C; c++) {
      const base = idx[c] * NI * K;
      for (let k = 0; k < K; k++) {
        let sm = 0;
        for (let i = 0; i < NI; i++) sm += flat[base + i * K + k];
        cnt[c * K + k] = sm / NI;
      }
    }
    let maxT = 0;
    for (let k = 0; k < K; k++) {
      let sm = 0;
      for (let c = 0; c < C; c++) sm += cnt[c * K + k];
      const m = sm / C;
      let v = 0;
      for (let c = 0; c < C; c++) { const d = cnt[c * K + k] - m; v += d * d; }
      v /= (C - 1);
      // 与 seCluster 逐字一致：Var(cluster mean) / (C·NI)
      const se = Math.sqrt(Math.max(v / (C * NI), 0));
      const t = se > 0 ? (m - obsMean[k]) / se : 0;
      const a = t < 0 ? -t : t;
      if (a > maxT) maxT = a;
    }
    boot[out++] = maxT;
  }
  return { boot, degenerate: deg };
}
// 向后兼容的便捷封装（selftest 用）
export function maxtSim(rng, { K, C, NI, rho, mu, Rmax }) {
  const d = maxtData(rng, { K, C, NI, rho, mu });
  const b = maxtBoot(rng, { y: d.y, obsMean: d.obsMean, K, R: Rmax });
  return { tObs: d.maxObs, maxObs: d.maxObs, boot: b.boot };
}
// 经验分位（线性插值）。接受 Array 或 TypedArray。
export function quantile(arr, q) {
  const a = Float64Array.from(arr).sort();
  if (a.length === 0) return NaN;
  const pos = (a.length - 1) * q;
  const lo = Math.floor(pos), hi = Math.ceil(pos);
  return a[lo] + (a[hi] - a[lo]) * (pos - lo);
}
// 用前 R 个 bootstrap 算 p 值；R 超过已有 bootstrap 数 ⇒ 抛错（不得静默截断）
export function maxtP(boot, maxObs, R) {
  if (R > boot.length) throw new Error(`maxtP: R=${R} > boot.length=${boot.length}`);
  let ge = 0;
  for (let r = 0; r < R; r++) if (boot[r] >= maxObs) ge++;
  return (1 + ge) / (R + 1);
}
// 前缀分位（不复制整段；用于 R 网格）
export function prefixQuantile(boot, R, q) {
  const a = boot.subarray(0, R);
  return quantile(a, q);
}
// 尾部概率：P(T* ≥ q̂) 的经验估计（用于 codex 的尾部 CI 判据）
export function tailProb(boot, R, qhat) {
  let ge = 0;
  for (let r = 0; r < R; r++) if (boot[r] >= qhat) ge++;
  return (ge + 1) / (R + 1);
}
// 二项 99% 双侧 CI（Wilson 分数区间，避免正态近似在 α=0.05 的偏差）
export function binomCI99(x, n) {
  if (n === 0) return [NaN, NaN];
  const z = 2.5758293035489004;
  const p = x / n;
  const den = 1 + z * z / n;
  const center = (p + z * z / (2 * n)) / den;
  const half = z * Math.sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / den;
  return [Math.max(0, center - half), Math.min(1, center + half)];
}

// CAL-MAXT-R v3（23 §1.3）：R* 由 q 与 p 的 MCSE 判据定，不再与 Rmax 自比。
//   R* = min{ R : 1.96·MCSE(q̂_{1−α}) ≤ ε_q  且  1.96·√(0.25/R) ≤ ε_p }
// 独立 2R 复验：用独立随机流再跑 2R 次，|q̂(R) − q̂(2R)| 须 ≤ 容差。
export function calMaxtPilot({ nsim = 400, Rmax = 20000, K = 4, C = MAXT.SCENARIO.C, NI = 4, rho = 0.5, delta = MAXT.SCENARIO.delta, seed = 20261205, verbose = false }) {
  const RGRID = MAXT.RGRID.filter((R) => R <= Rmax);
  if (RGRID.length === 0) throw new Error('Rmax smaller than min RGRID');
  const out = { cal: 'CAL-MAXT-R', status: 'PILOT', params: { nsim, Rmax, K, C, NI, rho, delta, seed, RGRID, epsQ: MAXT.EPS_Q, epsP: MAXT.EPS_P }, results: [] };
  const dataRng = mulberry32(seed);
  const bootRng = mulberry32(seed + 1);
  const verifyRng = mulberry32(seed + 3); // 独立 2R 复验流
  const mu0 = Array(K).fill(0);
  const mu1 = Array(K).fill(delta);
  const rejNull = Object.fromEntries(RGRID.map((R) => [R, 0]));
  const rejAlt = Object.fromEntries(RGRID.map((R) => [R, 0]));
  const qGrid = Object.fromEntries(RGRID.map((R) => [R, []]));
  const qGridLo = Object.fromEntries(RGRID.map((R) => [R, []])); // 分位 0.925（估密度用）
  const qGridHi = Object.fromEntries(RGRID.map((R) => [R, []])); // 分位 0.975
  const qVerify = Object.fromEntries(RGRID.map((R) => [R, []]));
  let degTotal = 0, bootTotal = 0;
  for (let s = 0; s < nsim; s++) {
    const a = maxtData(dataRng, { K, C, NI, rho, mu: mu0 });
    const b = maxtData(dataRng, { K, C, NI, rho, mu: mu1 });
    const ba = maxtBoot(bootRng, { y: a.y, obsMean: a.obsMean, K, R: Rmax });
    const bb = maxtBoot(bootRng, { y: b.y, obsMean: b.obsMean, K, R: Rmax });
    // 独立 2R 复验（对 null 数据 a 做）
    const va = maxtBoot(verifyRng, { y: a.y, obsMean: a.obsMean, K, R: Math.min(2 * Rmax, MAXT.R_MAX) });
    degTotal += ba.degenerate + bb.degenerate + va.degenerate;
    bootTotal += Rmax * 2 + Math.min(2 * Rmax, MAXT.R_MAX);
    for (const R of RGRID) {
      if (maxtP(ba.boot, a.maxObs, R) <= ALPHA) rejNull[R]++;
      if (maxtP(bb.boot, b.maxObs, R) <= ALPHA) rejAlt[R]++;
      qGrid[R].push(quantile(ba.boot.slice(0, R), 0.95));
      qGridLo[R].push(quantile(ba.boot.slice(0, R), 0.925));
      qGridHi[R].push(quantile(ba.boot.slice(0, R), 0.975));
      if (2 * R <= va.boot.length) qVerify[R].push(quantile(va.boot.slice(0, 2 * R), 0.95));
    }
  }
  const fwer = Object.fromEntries(RGRID.map((R) => [R, rejNull[R] / nsim]));
  const power = Object.fromEntries(RGRID.map((R) => [R, rejAlt[R] / nsim]));
  const seMc = Math.sqrt((ALPHA * (1 - ALPHA)) / nsim);
  const degRate = degTotal / Math.max(bootTotal, 1);
  // MCSE(q̂_{1−α})：**条件于数据**的 bootstrap 分位标准误
  //   MCSE ≈ √(α(1−α)/R) / f̂(q_{1−α})
  // f̂ 用同一样本的分位差估：f̂ = (q_{1−α+h} − q_{1−α−h}) / (2h)，h=0.025。
  // 不能用「跨 sim 的 q̂ 标准差/√nsim」——那是估计量的总变异（受数据噪声主导），R 再大也降不下去。
  const qMcse = Object.fromEntries(RGRID.map((R) => {
    const v = qGrid[R].filter(Number.isFinite);
    if (v.length < 2) return [R, NaN];
    const h = 0.025;
    const fhat = (mean(qGridHi[R]) - mean(qGridLo[R])) / (2 * h);
    const mc = fhat > 0 ? Math.sqrt(ALPHA * (1 - ALPHA) / R) / fhat : NaN;
    return [R, mc];
  }));
  const pMcse = Object.fromEntries(RGRID.map((R) => [R, Math.sqrt(0.25 / R)]));
  // 2R 复验：逐 sim 配对差 d_s = q̂_R,s − q̂_{2R},s；用 |mean(d)| 与 SE(d)/√nsim 判
  // （两流独立，d_s 的方差同时含两者 MC 误差；用其自身 SE 作容差，避免把 nsim 噪声当失败）
  const verifyDiff = Object.fromEntries(RGRID.map((R) => {
    const v1 = qGrid[R], v2 = qVerify[R];
    const n = Math.min(v1.length, v2.length);
    if (n < 2) return [R, NaN];
    const d = [];
    for (let i = 0; i < n; i++) if (Number.isFinite(v1[i]) && Number.isFinite(v2[i])) d.push(v1[i] - v2[i]);
    return [R, d.length > 1 ? Math.abs(mean(d)) / (Math.sqrt(varS(d) / d.length) || 1) : NaN]; // 返回 |mean|/SE
  }));
  const qOk = Object.fromEntries(RGRID.map((R) => [R, 1.96 * qMcse[R] <= MAXT.EPS_Q]));
  const pOk = Object.fromEntries(RGRID.map((R) => [R, 1.96 * pMcse[R] <= MAXT.EPS_P]));
  // verifyDiff 是 |mean(d)|/SE(d)；|z| ≤ 2.58（99% 双侧）视为一致。2R 不可用 ⇒ null。
  const vOk = Object.fromEntries(RGRID.map((R) => [R,
    Number.isFinite(verifyDiff[R]) ? verifyDiff[R] <= 2.58 : null]));
  const finish = (extra) => {
    out.results.push(Object.assign({ fwer, power, seMc, qMcse, pMcse, verifyDiff, qOk, pOk, vOk, degRate }, extra));
    out.segment = 'C';
    out.worlds = Array.from({ length: Math.min(nsim, 40) }, (_, i) => `C-${String(i + 1).padStart(4, '0')}`);
    if (verbose) console.log('MAXT', JSON.stringify(Object.assign({ fwer, power, qMcse, pMcse, verifyDiff }, extra)));
    return out;
  };
  if (degRate > 0.05) {
    out.verdict = 'PILOT-NOT-ESTIMABLE';
    return finish({ Rstar: null, why: 'degenerate-bootstrap-rate' });
  }
  // 功效只报告，不作 R 前提（codex 第 3 条）
  const powerRef = power[RGRID[RGRID.length - 1]];
  if (!(powerRef >= MAXT.POWER_MIN)) out.designUnderpowered = true;
  // 主判据 qOk ∧ pOk；2R 复验能跑就跑、跑了必须过（vOk===false 则否决；null=未跑不算失败）
  let Rstar = null, why = 'no-R-meets-MCSE';
  for (const R of RGRID) {
    if (qOk[R] && pOk[R] && vOk[R] !== false) { Rstar = R; why = 'mcse-met'; break; }
  }
  if (Rstar === null) {
    out.verdict = 'PILOT-NOT-ESTIMABLE';
    return finish({ Rstar: null, why, powerRef, designUnderpowered: !!out.designUnderpowered });
  }
  const fwerOk = fwer[Rstar] <= ALPHA + 2 * seMc;
  // 功效不足只影响「该场景能否用于确认性」，不影响 R 的 MC 可识别性（23 §1.3）
  if (fwerOk && out.designUnderpowered) out.verdict = 'PILOT-STABLE-DESIGN-UNDERPOWERED';
  else out.verdict = fwerOk ? 'PILOT-STABLE' : 'PILOT-NOT-ESTIMABLE';
  return finish({ Rstar, why, powerRef, fwerOk, designUnderpowered: !!out.designUnderpowered });
}

// ======================= CAL-FWER-α =======================
// 族内 Bonferroni → 族间 Holm。返回是否至少一个族显著。
export function fwerDecision(pByFam, alpha = ALPHA) {
  const famP = pByFam.map((ps) => Math.min(1, Math.min(...ps) * ps.length));
  const order = famP.map((p, i) => ({ p, i })).sort((a, b) => a.p - b.p);
  const m = order.length;
  for (let j = 0; j < m; j++) {
    if (order[j].p <= alpha / (m - j)) return true; // 该族拒绝 ⇒ 全局拒绝
    // Holm 逐步：一旦某步不拒绝即停
    break;
  }
  return false;
}
export function calFwerPilot({ nsim = FWER.NSIM, fam = FWER.FAM, alpha = ALPHA, dep = 'indep', seed = 20261206, verbose = false }) {
  const rng = mulberry32(seed);
  let rej = 0;
  const total = fam.reduce((a, b) => a + b, 0);
  for (let s = 0; s < nsim; s++) {
    let pByFam;
    if (dep === 'indep') {
      pByFam = fam.map((k) => Array.from({ length: k }, () => rng()));
    } else {
      // 相关：族内共享潜变量（高斯 copula），族间独立
      pByFam = fam.map((k) => {
        const latent = normal(rng);
        return Array.from({ length: k }, () => {
          const z = 0.7 * latent + Math.sqrt(1 - 0.49) * normal(rng);
          return 1 - normalCdf(z);
        });
      });
    }
    if (fwerDecision(pByFam, alpha)) rej++;
  }
  const fwer = rej / nsim;
  const seMc = Math.sqrt((alpha * (1 - alpha)) / nsim);
  const ok = fwer <= alpha + 2 * seMc;
  const out = {
    cal: 'CAL-FWER-α', status: 'PILOT',
    params: { nsim, fam, alpha, dep, seed, totalTests: total },
    results: [{ fwer, seMc, ok }],
    verdict: ok ? 'PILOT-STABLE' : 'PILOT-FAIL',
    segment: 'C',
    worlds: Array.from({ length: 40 }, (_, i) => `C-${String(i + 1).padStart(4, '0')}`),
  };
  if (verbose) console.log('FWER', JSON.stringify(out.results[0]));
  return out;
}
function normalCdf(z) {
  // erf 近似（Abramowitz–Stegun 7.1.26）
  const t = 1 / (1 + 0.3275911 * Math.abs(z) / Math.SQRT2);
  const y = 1 - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t - 0.284496736) * t + 0.254829592) * t * Math.exp(-(z * z) / 2);
  return z >= 0 ? 0.5 * (1 + y) : 0.5 * (1 - y);
}

// ======================= selftest =======================
function selftest() {
  let pass = 0, fail = 0;
  const ok = (c, m, extra = '') => { if (c) pass++; else { fail++; console.log('FAIL:', m, extra); } };

  // 1. 分位数参考
  ok(Math.abs(invNormal(0.975) - 1.959964) < 1e-4, 'invNormal 0.975', invNormal(0.975));
  ok(Math.abs(invNormal(0.025) + 1.959964) < 1e-4, 'invNormal 0.025');
  ok(Math.abs(invT(0.975, 10) - 2.228139) < 2e-3, 'invT 0.975 df10', invT(0.975, 10));

  // 2. Rubin 手算金例：Q=[1,2,3], U=[1,1,1] ⇒ Qbar=2, Ubar=1, B=1, T=1+4/3=1.3333
  const g = rubin([{ Q: 1, U: 1 }, { Q: 2, U: 1 }, { Q: 3, U: 1 }], 3);
  ok(Math.abs(g.Qbar - 2) < 1e-12 && Math.abs(g.Ubar - 1) < 1e-12 && Math.abs(g.B - 1) < 1e-12 && Math.abs(g.T - (1 + 4 / 3)) < 1e-12, 'rubin golden', JSON.stringify(g));
  const nuExpected = 2 * (1 + 1 / (4 / 3)) ** 2;
  ok(Math.abs(g.nu - nuExpected) < 1e-9, 'rubin nu', `${g.nu} vs ${nuExpected}`);

  // 3. M=1 必须 NOT-ESTIMABLE
  ok(rubin([{ Q: 1, U: 1 }], 1).status === 'NOT-ESTIMABLE', 'M=1 not estimable');

  // 4. B=0, U>0 ⇒ nu=Inf, 用正态分位
  const b0 = rubin([{ Q: 1, U: 1 }, { Q: 1, U: 1 }, { Q: 1, U: 1 }], 3);
  ok(b0.status === 'OK' && b0.nu === Infinity && Math.abs(b0.h - 1.959964) < 1e-5, 'B=0 nu=inf', JSON.stringify(b0));

  // 5. 非有限 U ⇒ NOT-ESTIMABLE
  ok(rubin([{ Q: 1, U: NaN }, { Q: 1, U: 1 }], 2).status === 'NOT-ESTIMABLE', 'NaN U');

  // 6. selectM v3 金例：签名 (hByM, hRef, seByM, coverByM, grid, hTol, seTol, minM, refM, minGap, coverMin)
  const zz = { 2: 0, 3: 0, 5: 0, 10: 0, 20: 0, 50: 0, 100: 0 };
  const cov = { 2: 0.95, 3: 0.95, 5: 0.95, 10: 0.95, 20: 0.95, 50: 0.95, 100: 0.95 };
  // 全部 h 相同、SE=0、覆盖 95% ⇒ 最小 M=5
  ok(selectM({ 2: 1, 3: 1, 5: 1, 10: 1, 20: 1, 50: 1, 100: 1 }, 1, zz, cov, MI.GRID, 0.05, 0.10, 5, 200, 50, 0.95).Mstar === 5, 'selectM golden');
  // h 在 M=10 之后才收敛（参照 0.69）⇒ 选 10
  ok(selectM({ 2: 1.0, 3: 0.90, 5: 0.80, 10: 0.70, 20: 0.69, 50: 0.69, 100: 0.69 }, 0.69, zz, cov, MI.GRID, 0.05, 0.10, 5, 200, 50, 0.95).Mstar === 10, 'selectM later-stable');
  // 永不收敛 ⇒ null（参照 100；M=100 时 gap=100 但 h=25 ≠ 100 仍不收敛）
  ok(selectM({ 2: 1, 3: 2, 5: 3, 10: 5, 20: 9, 50: 15, 100: 25 }, 100, zz, cov, MI.GRID, 0.05, 0.10, 5, 200, 50, 0.95).Mstar === null, 'selectM unstable');
  // SE 门：SE/h 超 10% ⇒ 不选
  const seBad = { 2: 0.5, 3: 0.5, 5: 0.5, 10: 0.5, 20: 0.5, 50: 0.5, 100: 0.5 };
  ok(selectM({ 2: 1, 3: 1, 5: 1, 10: 1, 20: 1, 50: 1, 100: 1 }, 1, seBad, cov, MI.GRID, 0.05, 0.10, 5, 200, 50, 0.95).Mstar === null, 'selectM se gate');
  // 覆盖门：覆盖率 0.80，n=40 ⇒ SE=6.3%，floor=0.95−12.6%=0.824，0.80<0.824 ⇒ 不选
  const covBad = { 2: 0.8, 3: 0.8, 5: 0.8, 10: 0.8, 20: 0.8, 50: 0.8, 100: 0.8 };
  ok(selectM({ 2: 1, 3: 1, 5: 1, 10: 1, 20: 1, 50: 1, 100: 1 }, 1, zz, covBad, MI.GRID, 0.05, 0.10, 5, 200, 50, 0.95, 40).Mstar === null, 'selectM cover gate');
  // 覆盖率 0.90 且 n=400（SE=1.5%）⇒ floor=0.92，0.90<0.92 ⇒ 不选
  const covMid = { 2: 0.9, 3: 0.9, 5: 0.9, 10: 0.9, 20: 0.9, 50: 0.9, 100: 0.9 };
  ok(selectM({ 2: 1, 3: 1, 5: 1, 10: 1, 20: 1, 50: 1, 100: 1 }, 1, zz, covMid, MI.GRID, 0.05, 0.10, 5, 200, 50, 0.95, 400).Mstar === null, 'selectM cover gate n400');
  // 参照距离：refM=54, minGap=50 ⇒ 只允许 M≤4，网格最小 5 ⇒ null
  ok(selectM({ 2: 1, 3: 1, 5: 1, 10: 1, 20: 1, 50: 1, 100: 1 }, 1, zz, cov, MI.GRID, 0.05, 0.10, 5, 54, 50, 0.95).Mstar === null, 'selectM ref gap');
  // refM=55 ⇒ 允许 M≤5 ⇒ 选 5
  ok(selectM({ 2: 1, 3: 1, 5: 1, 10: 1, 20: 1, 50: 1, 100: 1 }, 1, zz, cov, MI.GRID, 0.05, 0.10, 5, 55, 50, 0.95).Mstar === 5, 'selectM ref gap ok');

  // 7. maxtP 边界：观测最大值超过所有 bootstrap ⇒ p=1/(R+1)；都小于 ⇒ 1
  ok(Math.abs(maxtP([0, 0, 0], 5, 3) - 1 / 4) < 1e-12, 'maxtP max');
  ok(Math.abs(maxtP([10, 10, 10], 5, 3) - 1) < 1e-12, 'maxtP min');

  // 7b. maxtBoot 退化簇重抽：C=2 时抽到同簇的概率高，degenerate>0 但输出长度仍=R
  {
    const y = [[[0, 0, 0, 0], [1, 1, 1, 1]], [[2, 2, 2, 2], [3, 3, 3, 3]]];
    const rng = mulberry32(99);
    const b = maxtBoot(rng, { y, obsMean: [1.5, 1.5, 1.5, 1.5], K: 4, R: 50 });
    ok(b.boot.length === 50, 'maxtBoot length', b.boot.length);
    ok(b.degenerate > 0, 'maxtBoot degenerate detected', b.degenerate);
    ok(b.boot.every(Number.isFinite), 'maxtBoot finite');
  }
  // 7c. quantile
  ok(Math.abs(quantile([1, 2, 3, 4], 0.5) - 2.5) < 1e-12, 'quantile median');
  ok(Math.abs(quantile([1, 2, 3, 4], 0.95) - 3.85) < 1e-12, 'quantile 95');

  // 8. fwerDecision：全 null 全 p=1 ⇒ 不拒绝；一显著族 ⇒ 拒绝
  ok(fwerDecision([[1, 1], [1, 1, 1, 1], [1, 1, 1], [1, 1]]) === false, 'fwer no reject');
  ok(fwerDecision([[1e-4, 1], [1, 1, 1, 1], [1, 1, 1], [1, 1]]) === true, 'fwer reject fam1');
  // Holm 金例：两个族 p=[0.03,0.04]，alpha=.05，m=2：最小 0.03 > .025 ⇒ 不拒绝
  ok(fwerDecision([[0.03], [0.04]]) === false, 'holm stepdown golden');
  ok(fwerDecision([[0.02], [0.04]]) === true, 'holm reject golden');

  // 9. 覆盖率快速冒烟：MI 程序在 f=0.25 时区间应覆盖真值 Δ=0.5 约 95%
  {
    const rng = mulberry32(12345);
    let cover = 0, n = 0;
    for (let w = 0; w < 60; w++) {
      const res = miWorld(rng, { N: 40, f: 0.25, mu0: 0, mu1: 0.5, Mmax: 20 });
      if (!res) continue;
      const r = rubin(res.draws, 20);
      if (r.status !== 'OK') continue;
      n++;
      const lo = r.Qbar - r.h, hi = r.Qbar + r.h;
      if (lo <= 0.5 && 0.5 <= hi) cover++;
    }
    const cov = cover / n;
    ok(cov >= 0.85 && cov <= 1.0, 'MI coverage smoke', `cov=${cov.toFixed(3)} n=${n}`);
  }

  // 10. MAXT 冒烟：null 下 p 值不应系统性 < 0.05
  {
    const rng = mulberry32(777);
    let rej = 0, n = 100;
    for (let s = 0; s < n; s++) {
      const a = maxtSim(rng, { K: 4, C: 8, NI: 4, rho: 0.5, mu: [0, 0, 0, 0], Rmax: 200 });
      if (maxtP(a.boot, a.maxObs, 200) <= 0.05) rej++;
    }
    ok(rej / n <= 0.15, 'MAXT null smoke', `rate=${rej / n}`);
  }

  // 11. 快版 maxtBoot 与手算 seCluster **逐位**对账（2026-12-04 提速后必须保留）
  {
    const d = maxtData(mulberry32(9), { K: 4, C: 8, NI: 4, rho: 0.5, mu: [0, 0, 0, 0] });
    // 手算第 0 个 boot 值：固定 idx 序列
    const br = mulberry32(11);
    const idx = [];
    for (let c = 0; c < 8; c++) idx.push((br() * 8) | 0);
    const by = idx.map((j) => d.y[j]);
    let mx = 0;
    for (let k = 0; k < 4; k++) {
      const se = seCluster(by, k);
      const t = se > 0 ? (meanAt(by, k) - d.obsMean[k]) / se : 0;
      mx = Math.max(mx, Math.abs(t));
    }
    const b = maxtBoot(mulberry32(11), { y: d.y, obsMean: d.obsMean, K: 4, R: 1 });
    ok(b.boot[0] === mx, 'maxtBoot fast == hand (bit-exact)', `${b.boot[0]} vs ${mx}`);
  }
  // 12. 分位与尾部概率
  {
    const a = Float64Array.from([1, 2, 3, 4]);
    ok(Math.abs(quantile(a, 0.5) - 2.5) < 1e-12, 'quantile typed median');
    ok(Math.abs(prefixQuantile(a, 4, 0.95) - 3.85) < 1e-12, 'prefixQuantile');
    // 3 个值 ≥ 2 ⇒ (3+1)/(4+1) = 0.8（(x+1)/(n+1) 估计，含 1 的连续性修正）
    ok(Math.abs(tailProb(a, 4, 2) - 0.8) < 1e-12, 'tailProb');
    const ci = binomCI99(5, 100);
    ok(ci[0] < 0.05 && ci[1] > 0.05, 'binomCI99 contains p');
  }
  // 13. R_MIN 推导自检（codex 两条判据取严）
  {
    const pR = Math.ceil((2 * ALPHA * (1 - 2 * ALPHA)) / MAXT.DELTA_MC ** 2);
    const z = 2.5758293035489004;
    const qR = Math.ceil((z * z * ALPHA * (1 - ALPHA)) / MAXT.DELTA_MC ** 2);
    ok(pR === 360001, 'R_MIN(p) = 360001', pR);
    ok(qR === 1260631, 'R_MIN(q) = 1260631', qR);
    ok(MAXT.R_MAX >= 2 * Math.max(pR, qR), 'R_MAX >= 2*R_MIN（2R 复验需要）', MAXT.R_MAX);
  }

  console.log(`SELFTEST ${fail === 0 ? 'PASS' : 'FAIL'} pass=${pass} fail=${fail}`);
  return fail === 0;
}

// ======================= main =======================
const isMain = !!process.argv[1] && path.basename(process.argv[1]) === path.basename(fileURLToPath(import.meta.url));
const args = process.argv.slice(2);
if (isMain && args.includes('--selftest')) process.exit(selftest() ? 0 : 1);
if (isMain && args.includes('--pilot')) {
  const quick = args.includes('--quick');
  const t0 = Date.now();
  const mi = calMiPilot({ worlds: quick ? 8 : 40, N: quick ? 20 : 40, nRep: quick ? 3 : MI.N_REP, verbose: true });
  const mx = calMaxtPilot({ nsim: quick ? 20 : 200, Rmax: quick ? 1000 : 20000, verbose: true });
  const mxLow = calMaxtPilot({ nsim: quick ? 20 : 200, Rmax: quick ? 1000 : 20000, C: 8, delta: 0.5, seed: 20261208, verbose: true });
  const fw = calFwerPilot({ nsim: quick ? 2000 : 20000, dep: 'indep', verbose: true });
  const fw2 = calFwerPilot({ nsim: quick ? 2000 : 20000, dep: 'corr', seed: 20261207, verbose: true });
  const meta = {
    protocol: 'docs/redesign/18-CAL-PHASE-A-主路.md',
    mode: quick ? 'quick' : 'pilot',
    program_sha256: sha256File(fileURLToPath(import.meta.url)),
    rng_sha256: sha256File(path.join(here, 'rng.mjs')),
    seg_sha256: sha256File(path.join(here, 'seg.mjs')),
    ran_at_utc: new Date().toISOString(),
    wall_ms: Date.now() - t0,
  };
  for (const [name, obj] of [['pilot-CAL-MI-M.json', mi], ['pilot-CAL-MAXT-R.json', mx], ['pilot-CAL-MAXT-R-lowpower.json', mxLow], ['pilot-CAL-FWER-indep.json', fw], ['pilot-CAL-FWER-corr.json', fw2]]) {
    // 确定性：content_sha256 只覆盖结果（不含 meta 的时间戳/wall_ms），两次运行必须相同
    const payload = JSON.stringify({ cal: obj.cal, params: obj.params, results: obj.results, verdict: obj.verdict, segment: obj.segment, worlds: obj.worlds });
    obj.content_sha256 = crypto.createHash('sha256').update(payload).digest('hex');
    obj.meta = meta;
    console.log('wrote', writeJson(name, obj), obj.content_sha256);
  }
  console.log('DONE', JSON.stringify({ mi: mi.verdict, maxt: mx.verdict, maxtLow: mxLow.verdict, fwer: fw.verdict, fwerCorr: fw2.verdict, wall_ms: meta.wall_ms }));
  process.exit(0);
}
if (isMain) { console.error('usage: cal-stat.mjs --selftest | --pilot [--quick]'); process.exit(2); }
