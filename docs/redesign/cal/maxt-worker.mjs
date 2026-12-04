// CAL-MAXT-R 单 sim worker（worker_threads）。
// 输入：{ simIndex, baseSeed, R, K, C, NI, rho, delta }
// 输出：{ simIndex, qhat, tailExceed, tailDraws, pNull, pAlt, degenerate }
// 确定性：每个 sim 的 RNG 只由 (baseSeed, simIndex, streamTag) 决定，与调度顺序无关。
import { parentPort } from 'node:worker_threads';
import { mulberry32 } from './rng.mjs';
import { maxtData, maxtBoot, quantile, maxtP } from './cal-stat.mjs';

// 稳定整数混合（splitmix32 风格），保证不同 (base, idx, tag) 产生独立流
function mix(a, b, c) {
  let x = (a ^ 0x9e3779b9) >>> 0;
  x = Math.imul(x ^ (x >>> 16), 0x21f0aaad) >>> 0;
  x = (x ^ b) >>> 0;
  x = Math.imul(x ^ (x >>> 15), 0x735a2d97) >>> 0;
  x = (x ^ c) >>> 0;
  x = Math.imul(x ^ (x >>> 15), 0x85ebca6b) >>> 0;
  return (x ^ (x >>> 13)) >>> 0;
}

export function runOneSim({ simIndex, baseSeed, R, K, C, NI, rho, delta }) {
  const mu0 = new Array(K).fill(0);
  const mu1 = new Array(K).fill(delta);
  const a = maxtData(mulberry32(mix(baseSeed, simIndex, 1)), { K, C, NI, rho, mu: mu0 });
  const b = maxtData(mulberry32(mix(baseSeed, simIndex, 2)), { K, C, NI, rho, mu: mu1 });
  // 标定流（算 q̂ 与 p 值）
  const b1 = maxtBoot(mulberry32(mix(baseSeed, simIndex, 3)), { y: a.y, obsMean: a.obsMean, K, R });
  const qhat = quantile(b1.boot, 0.95);
  const pNull = maxtP(b1.boot, a.maxObs, R);
  // 独立流（尾部概率检查；与标定流独立）
  const b2 = maxtBoot(mulberry32(mix(baseSeed, simIndex, 4)), { y: a.y, obsMean: a.obsMean, K, R });
  let exceed = 0;
  for (let r = 0; r < R; r++) if (b2.boot[r] >= qhat) exceed++;
  // 备择流（功效）
  const b3 = maxtBoot(mulberry32(mix(baseSeed, simIndex, 5)), { y: b.y, obsMean: b.obsMean, K, R });
  const pAlt = maxtP(b3.boot, b.maxObs, R);
  return {
    simIndex,
    qhat,
    tailExceed: exceed,
    tailDraws: R,
    pNull,
    pAlt,
    degenerate: b1.degenerate + b2.degenerate + b3.degenerate,
  };
}

if (parentPort) {
  parentPort.on('message', (msg) => {
    if (msg && msg.type === 'run') {
      parentPort.postMessage({ type: 'result', simIndex: msg.payload.simIndex, result: runOneSim(msg.payload) });
    } else if (msg && msg.type === 'exit') {
      process.exit(0);
    }
  });
}
