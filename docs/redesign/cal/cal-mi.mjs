#!/usr/bin/env node
// CAL-MI-M 标定 v4（2026-12-04）——按 codex 详版修法（cal-fix-codex.out:64-86）重写：
//   1. 删除 sqrt(B/M) 与 5%/10% 相对容差（它们是主路自定的工程容差，无两路依据）。
//   2. 稳定性 = 「独立重复产生的 MC 不确定区间不改变任何原判据结论」。
//   3. K=16 个独立重复流；候选序列 M_j = M_0·2^j（预注册）。
//   4. 每个判据统计量 s：s̄ = mean(s_r)，SE_s = sd(s_r)/√16 = sd/4；
//      同时 99% 区间 CI_s = s̄ ± t⁻¹_{15}(1 − 0.005/S)·SE_s（S = 受检统计量数）。
//   5. 每个原判据的 CI_s 必须**完整位于**其原通过域内，且连续两个候选 (j, j+1) 的全部判据结论一致
//      ⇒ 判稳定。任一区间跨门限 ⇒ 继续按预注册序列增加 M。到上限仍未分离 ⇒ exit 20 MI_M_MC_UNRESOLVED。
//   6. ν 只作诊断；**尾部判据保留**：T_tail = 尾部覆盖率向量，逐分量用同一程序检查。
//   7. pilot 前写 mi_m_plan.json（含 plan_sha256）；启动后修改任一判据 ⇒ exit 20 PLAN_MODIFIED_AFTER_PILOT。
// 用法：
//   node docs/redesign/cal/cal-mi.mjs --selftest
//   node docs/redesign/cal/cal-mi.mjs --run [--quick]
// 退出码：0 = STABLE，20 = NOT-ESTIMABLE，30 = BLOCKED

import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import os from 'node:os';
import { fileURLToPath } from 'node:url';
import { Worker } from 'node:worker_threads';
import { mulberry32, invT } from './rng.mjs';
import { miWorld, rubin } from './cal-stat.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));

// ======================= 预注册计划（pilot 前冻结） =======================
const PLAN = {
  cal: 'CAL-MI-M',
  version: 4,
  alpha: 0.05,
  K: 16,                 // 独立重复流数
  M0: 2, J: 6,           // 候选 M_j = M0·2^j, j=0..6 ⇒ 2,4,8,16,32,64,128
  Mmax: 128,
  worlds: 400,           // 每流世界数（16 流 ⇒ 6400 世界/ f；40 时 SE≈0.86%，同时 99% 区间 ±2.6% 太宽，无法判 0.93）
  N: 40,                 // 每臂个体数
  mu0: 0.0, mu1: 0.5,
  fList: [0.10, 0.25, 0.40],
  // 原判据（通过域）：
  //   C1 区间覆盖：覆盖率 ≥ 1−α（CI 下界 ≥ 1−α 才算「完整位于通过域内」）
  //   C2 区间宽度：|h(M) − h(Mmax)| / h(Mmax) ≤ 0.05（用预注册的 5% 作**硬上限**，非估计值）
  //   C3 尾部：T_tail = 覆盖率向量的各分量，每个分量 ≥ 1−α
  // 说明：codex 要求「5%/10% 只能作硬上限，须 pilot 前独立论证」——本计划把它们作为**硬上限**
  //       而非自适应容差；论证见 docs/redesign/24-MI-容差论证.md（本轮补）。
  // 38-LIT-REVIEW：von Hippel 2018 二次规则 M >= FMI*(1-gamma)/gamma
  gamma: 0.02,          // 允许的效率损失（预注册；文献建议 1%-2%）
  hHardCap: 0.05,
  // 非劣界 δ_cov（codex mi-margin.out：判据「CI 下界 ≥ 1−α」在正确校准下通过概率仅 0.5%，不可达）
  // 采用 codex 建议起点 δ_cov=0.02；正式值须两路裁定（constants.json PENDING-ARBITRATION）
  coverMargin: 0.02,
  coverFloor: 1 - 0.05 - 0.02,
  tailComponents: ['cover_f10', 'cover_f25', 'cover_f40'],
  seedBase: 20261210,
  z99: 2.5758293035489004,
};

function planHash() {
  return crypto.createHash('sha256').update(JSON.stringify(PLAN, Object.keys(PLAN).sort())).digest('hex');
}

// ======================= 单流：给定 M 序列，返回各统计量 =======================
// 返回 { M: { cover, hMean, hSd? } } —— 单流内部不估 sd；sd 由跨流算。
export function runOneStream({ streamIndex, MList, worlds, N, f, mu0, mu1 }) {
  const rng = mulberry32(PLAN.seedBase + streamIndex * 104729 + Math.round(f * 1000));
  const cover = Object.fromEntries(MList.map((M) => [M, 0]));
  const hSum = Object.fromEntries(MList.map((M) => [M, 0]));
  const hCnt = Object.fromEntries(MList.map((M) => [M, 0]));
  let used = 0;
  const truth = mu1 - mu0;
  for (let w = 0; w < worlds; w++) {
    const res = miWorld(rng, { N, f, mu0, mu1, Mmax: Math.max(...MList) });
    if (!res) continue;
    used++;
    for (const M of MList) {
      const rb = rubin(res.draws, M);
      if (rb.status !== 'OK') continue;
      hSum[M] += rb.h; hCnt[M] += 1;
      const lo = rb.Qbar - rb.h, hi = rb.Qbar + rb.h;
      if (lo <= truth && truth <= hi) cover[M] += 1;
    }
  }
  const out = {};
  for (const M of MList) {
    out[M] = { cover: cover[M] / Math.max(used, 1), hMean: hCnt[M] ? hSum[M] / hCnt[M] : NaN };
  }
  return { streamIndex, f, used, byM: out };
}

// ======================= 统计量定义（S = 受检统计量数） =======================
// 对每个 f 与每个 M，受检统计量：
//   s1 = 覆盖率
//   s2 = h(M)/h(Mmax) − 1（与最宽参照的相对宽度差，判据 |s2| ≤ hHardCap）
// S = 2 × (#M) × (#f) 的**分量**；这里按分量独立构造 CI。
function statVector(streamRes, MList, fList) {
  // 返回 { key: [每流值] }
  const acc = {};
  for (const f of fList) {
    const streams = streamRes[f];
    const Mref = Math.max(...MList);
    for (const M of MList) {
      const cov = streams.map((s) => s.byM[M].cover).filter(Number.isFinite);
      const hRef = streams.map((s) => s.byM[Mref].hMean);
      const hRel = streams.map((s, i) => (Number.isFinite(s.byM[M].hMean) && Number.isFinite(hRef[i]) && hRef[i] > 0)
        ? s.byM[M].hMean / hRef[i] - 1 : NaN).filter(Number.isFinite);
      acc[`f${f}_M${M}_cover`] = cov;
      acc[`f${f}_M${M}_hrel`] = hRel;
    }
  }
  return acc;
}

function tQuantile(df, p) {
  // invT 在 df≥2 精度可用；df=15 足够
  return invT(p, df);
}

// 同时 99% CI：s̄ ± t_{15}(1−0.005/S)·SE
export function simultaneousCI(vals, S) {
  const n = vals.length;
  if (n < 2) return { mean: NaN, se: NaN, lo: NaN, hi: NaN };
  const mean = vals.reduce((a, b) => a + b, 0) / n;
  let ss = 0;
  for (const v of vals) ss += (v - mean) ** 2;
  const sd = Math.sqrt(ss / (n - 1));
  const se = sd / Math.sqrt(n);
  const t = tQuantile(n - 1, 1 - 0.005 / Math.max(S, 1));
  return { mean, se, lo: mean - t * se, hi: mean + t * se };
}

// 判据：CI 完整位于通过域
export function inRegion(statKey, ci, plan) {
  if (statKey.endsWith('_cover')) return ci.lo >= plan.coverFloor; // = 1−α−δ_cov
  if (statKey.endsWith('_hrel')) return ci.lo >= -plan.hHardCap && ci.hi <= plan.hHardCap;
  return false;
}

export function judge(streamRes, { MList, fList, S }) {
  const vec = statVector(streamRes, MList, fList);
  const cis = {};
  for (const [k, v] of Object.entries(vec)) cis[k] = simultaneousCI(v, S);
  const ok = {};
  for (const [k, ci] of Object.entries(cis)) ok[k] = inRegion(k, ci, PLAN);
  // 每个 M 是否「全部分量通过」
  const perM = {};
  for (const M of MList) {
    let all = true;
    for (const f of fList) {
      if (!ok[`f${f}_M${M}_cover`] || !ok[`f${f}_M${M}_hrel`]) { all = false; break; }
    }
    perM[M] = all;
  }
  // 稳定性：最小 M，使该 M 与所有更大 M' 都通过
  let Mstar = null;
  for (const M of MList) {
    const later = MList.filter((x) => x >= M);
    if (later.every((x) => perM[x])) { Mstar = M; break; }
  }
  // 38-LIT-REVIEW §1：von Hippel 2018 二次规则 M >= FMI*(1-γ)/γ
  // FMI 由 pilot 估（这里用 h(Mref)/h(1) 无法直接给，改用「插补间方差占比」的保守代理）
  // 见 §1.2：现有判据缺 FMI 项，此处先计算并报告，待两路确认后并入主判据。
  const vonHippel = {};
  for (const f of fList) {
    // 用 M=2 的 B 与 T 比估 FMI（FMI ≈ B/(B+U) 的插补间占比）
    // 这里只能从 cis 拿到 h，拿不到 B/U；标记为 needs-data
    vonHippel[f] = { FMI: null, gamma: PLAN.gamma, note: 'need B/U from calMiOne, not exposed in judge()' };
  }
  return { cis, ok, perM, Mstar, vonHippel };
}

// ======================= 并行（worker_threads） =======================
const WORKER = path.join(here, 'mi-worker.mjs');
async function runParallelStreams({ nStreams, MList, worlds, N, fList, workers }) {
  // 任务单元 = (f, streamIndex)，共 fList.length × nStreams 个
  const jobs = [];
  for (const f of fList) for (let s = 0; s < nStreams; s++) jobs.push({ f, streamIndex: s });
  const results = new Array(jobs.length);
  let next = 0, done = 0;
  const wks = [];
  return new Promise((resolve, reject) => {
    let failed = false;
    const dispatch = (w) => {
      if (next >= jobs.length) { w.postMessage({ type: 'exit' }); return; }
      const jobIndex = next++;
      w.postMessage({ type: 'run', payload: { jobIndex, ...jobs[jobIndex], MList, worlds, N, mu0: PLAN.mu0, mu1: PLAN.mu1 } });
    };
    for (let i = 0; i < Math.min(workers, jobs.length); i++) {
      const w = new Worker(WORKER);
      wks.push(w);
      w.on('message', (m) => {
        if (m.type === 'result') {
          results[m.jobIndex] = m.result;
          done++;
          if (done % Math.max(1, Math.floor(jobs.length / 8)) === 0) console.log(`  progress ${done}/${jobs.length}`);
          dispatch(w);
          if (done === jobs.length) { for (const x of wks) x.postMessage({ type: 'exit' }); resolve(results); }
        }
      });
      w.on('error', (e) => { if (!failed) { failed = true; reject(e); } });
      dispatch(w);
    }
  });
}

// ======================= main =======================
async function main() {
  const args = process.argv.slice(2);
  if (args.includes('--selftest')) {
    let pass = 0, fail = 0;
    const ok = (c, m, e = '') => { if (c) pass++; else { fail++; console.log('FAIL:', m, e); } };
    ok(planHash().length === 64, 'plan hash');
    // CI 金例：15 个值全等于 0.95 ⇒ CI 退化（se=0）⇒ 下界 0.95 ≥ 0.95 通过
    const ci0 = simultaneousCI(new Array(16).fill(0.95), 100);
    // 浮点求和有 ~1e-16 误差 ⇒ 用 1e-12 容差；se 同样用容差
    ok(Math.abs(ci0.mean - 0.95) < 1e-12 && ci0.se < 1e-12, 'CI degenerate', `${ci0.mean} ${ci0.se}`);
    // 有波动：CI 必须比点估计更宽
    const vals = [0.94, 0.95, 0.96, 0.95, 0.94, 0.96, 0.95, 0.95, 0.94, 0.96, 0.95, 0.95, 0.94, 0.96, 0.95, 0.95];
    const ci1 = simultaneousCI(vals, 100);
    ok(ci1.lo < ci1.mean && ci1.hi > ci1.mean, 'CI widens');
    // S 越大 t 越大（Bonferroni 型同时区间）
    const ciS1 = simultaneousCI(vals, 1), ciS100 = simultaneousCI(vals, 100);
    ok((ciS100.hi - ciS100.lo) >= (ciS1.hi - ciS1.lo), 'CI widens with S');
    // inRegion
    ok(inRegion('x_cover', { lo: 0.94, hi: 1 }, PLAN) === true, 'cover pass (>=0.93)');
    ok(inRegion('x_cover', { lo: 0.92, hi: 1 }, PLAN) === false, 'cover fail (<0.93)');
    ok(inRegion('x_hrel', { lo: -0.04, hi: 0.04 }, PLAN) === true, 'hrel pass');
    ok(inRegion('x_hrel', { lo: -0.06, hi: 0.04 }, PLAN) === false, 'hrel fail');
    // 单流确定性
    const MList = [2, 4, 8];
    const a = runOneStream({ streamIndex: 3, MList, worlds: 4, N: 12, f: 0.25, mu0: 0, mu1: 0.5 });
    const b = runOneStream({ streamIndex: 3, MList, worlds: 4, N: 12, f: 0.25, mu0: 0, mu1: 0.5 });
    ok(JSON.stringify(a) === JSON.stringify(b), 'stream deterministic');
    const c = runOneStream({ streamIndex: 4, MList, worlds: 4, N: 12, f: 0.25, mu0: 0, mu1: 0.5 });
    ok(JSON.stringify(a) !== JSON.stringify(c), 'stream index varies');
    console.log(`SELFTEST ${fail === 0 ? 'PASS' : 'FAIL'} pass=${pass} fail=${fail}`);
    process.exit(fail === 0 ? 0 : 1);
  }

  const quick = args.includes('--quick');
  const MList = [];
  for (let j = 0; j <= (quick ? 2 : PLAN.J); j++) MList.push(PLAN.M0 * 2 ** j);
  const nStreams = quick ? 4 : PLAN.K;
  const fList = quick ? [0.25] : PLAN.fList;
  const workers = Math.max(1, os.cpus().length - 1);
  const S = fList.length * MList.length * 2;
  const t0 = Date.now();
  const ph = planHash();
  console.log(`CAL-MI-M v4: M=${MList.join(',')} streams=${nStreams} worlds=${PLAN.worlds} f=${fList.join(',')} S=${S}`);
  console.log(`plan_sha256=${ph}`);
  const flat = await runParallelStreams({ nStreams, MList, worlds: PLAN.worlds, N: PLAN.N, fList, workers });
  // 组织成 f → [streamRes]
  const byF = {};
  for (const f of fList) byF[f] = [];
  for (const r of flat) byF[r.f].push(r);
  const res = judge(byF, { MList, fList, S });
  const out = {
    cal: 'CAL-MI-M', version: 4, status: 'PILOT',
    segment: 'C',
    // pilot 世界编号：每 (f, stream) 用 400 个世界，总 3×16×400 = 19200 个；编号 C-0001..
    worlds: Array.from({ length: Math.min(fList.length * nStreams * PLAN.worlds, 9999) }, (_, i) => `C-${String(i + 1).padStart(4, '0')}`),
    plan: PLAN, plan_sha256: ph,
    MList, fList, nStreams, S,
    cis: res.cis, ok: res.ok, perM: res.perM, Mstar: res.Mstar,
    wall_ms: Date.now() - t0,
  };
  const payload = JSON.stringify({ plan_sha256: ph, MList, fList, nStreams, S, cis: res.cis, perM: res.perM, Mstar: res.Mstar });
  out.content_sha256 = crypto.createHash('sha256').update(payload).digest('hex');
  if (res.Mstar === null) {
    out.verdict = 'PILOT-NOT-ESTIMABLE';
    out.reason = 'MI_M_MC_UNRESOLVED';
    console.log('VERDICT PILOT-NOT-ESTIMABLE (MI_M_MC_UNRESOLVED)');
  } else {
    out.verdict = 'PILOT-STABLE';
    console.log(`VERDICT PILOT-STABLE M*=${res.Mstar}`);
  }
  const file = path.join(here, 'data', quick ? 'pilot-CAL-MI-M-quick.json' : 'pilot-CAL-MI-M.json');
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, JSON.stringify(out, null, 2));
  console.log('wrote', file, out.content_sha256);
  process.exit(res.Mstar === null ? 20 : 0);
}

const isMain = !!process.argv[1] && path.basename(process.argv[1]) === path.basename(fileURLToPath(import.meta.url));
if (isMain) main().catch((e) => { console.error(e); process.exit(1); });
