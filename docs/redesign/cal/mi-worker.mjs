// CAL-MI-M 单流 worker。
// 输入：{ jobIndex, f, streamIndex, MList, worlds, N, mu0, mu1 }
// 输出：{ jobIndex, result: { streamIndex, f, used, byM } }
import { parentPort } from 'node:worker_threads';
import { runOneStream } from './cal-mi.mjs';

if (parentPort) {
  parentPort.on('message', (msg) => {
    if (msg && msg.type === 'run') {
      const { jobIndex, ...rest } = msg.payload;
      const result = runOneStream(rest);
      parentPort.postMessage({ type: 'result', jobIndex, result });
    } else if (msg && msg.type === 'exit') {
      process.exit(0);
    }
  });
}
