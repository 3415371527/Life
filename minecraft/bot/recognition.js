'use strict';
// 内容识别层（复刻车万女仆 tag 机制）：把「原版/模组 物品·方块·怪物」按语义 tag 归类，
// 数据文件驱动、可扩展，不用散装硬编码。识别文件 = vanilla tag，兼容文件 = optional tag（模组）。
//
// 匹配规则（codex 修点）：精确名保留 namespace:path 全名（foo:water 不会误命中 minecraft:water）；
// suffix 规则才去 namespace（foo:oak_log → oak_log 命中 _log）。
const fs = require('fs');
const path = require('path');

function load() {
  const rec = JSON.parse(fs.readFileSync(path.join(__dirname, 'recognition.json'), 'utf8'));
  let compat = {};
  try {
    compat = JSON.parse(fs.readFileSync(path.join(__dirname, 'compat.json'), 'utf8'));
  } catch (e) { /* 无兼容文件 = 纯 vanilla */ }

  // 合并：compat 扩/覆盖 rec（同 tag 的 names + suffixes 合并）。
  const merged = {};
  for (const [tag, def] of Object.entries(rec)) {
    if (tag.startsWith('_')) continue;
    merged[tag] = { names: (def.names || []).slice(), suffixes: (def.suffixes || []).slice() };
  }
  for (const [tag, def] of Object.entries(compat)) {
    if (tag.startsWith('_')) continue;
    if (!merged[tag]) merged[tag] = { names: [], suffixes: [] };
    merged[tag].names = merged[tag].names.concat(def.names || []);
    merged[tag].suffixes = merged[tag].suffixes.concat(def.suffixes || []);
  }

  const tags = {};
  for (const [tag, def] of Object.entries(merged)) {
    tags[tag] = {
      names: new Set(def.names.map((n) => (n || '').toLowerCase())),
      suffixes: def.suffixes.map((s) => (s || '').toLowerCase()),
    };
  }
  return tags;
}

function makeMatcher(tags) {
  return function matchesTag(tag, name) {
    const t = tags[tag];
    if (!t) return false;
    const raw = (name || '').toLowerCase();
    // 精确名：保留全名（namespace:path）。
    if (t.names.has(raw)) return true;
    // suffix：去 namespace 后匹配。
    const p = raw.split(':').pop();
    return t.suffixes.some((s) => p.endsWith(s));
  };
}

module.exports = { load, makeMatcher };
