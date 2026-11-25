#!/usr/bin/env bash
# 三方实现客观打分（关键词/结构层面，不做审美判断）
# 用法: bash score.sh
cd "$(dirname "$0")" || exit 1

cols=()
for d in ds codex claude; do
  f="$d/index.html"
  [ -f "$f" ] && cols+=("$d")
done

printf "%-46s" "检查项"
for c in "${cols[@]}"; do printf "%-10s" "$c"; done
echo
printf -- "--------------------------------------------------------------------\n"

chk() { # $1=label $2=pattern
  printf "%-46s" "$1"
  for c in "${cols[@]}"; do
    n=$(grep -Ec "$2" "$c/index.html" 2>/dev/null || echo 0)
    if [ "$n" -gt 0 ]; then printf "%-10s" "OK($n)"; else printf "%-10s" "--"; fi
  done
  echo
}

num() { printf "%-46s" "$1"; for c in "${cols[@]}"; do printf "%-10s" "$2"; done; echo; }

echo "[规模]"
for c in "${cols[@]}"; do
  printf "  %-10s lines=%-6s bytes=%-8s\n" "$c" "$(wc -l < "$c/index.html")" "$(wc -c < "$c/index.html")"
done
echo

printf "%-46s" "1  无外链 (script src / import / https)"
for c in "${cols[@]}"; do
  a=$(grep -c '<script src=' "$c/index.html"); b=$(grep -c '^[[:space:]]*import ' "$c/index.html"); e=$(grep -c 'https://' "$c/index.html")
  printf "%-10s" "$((a+b+e))"
done
echo "  (0=合格)"

chk "2  呆毛/头饰/瞳/围裙/鲸尾"      "呆毛|ahoge"
chk "2  呼吸 breath"                 "breath|呼吸"
chk "2  眨眼 blink"                  "blink|眨眼"
chk "3  水面线 waterline"            "waterline|水面线|water-line"
chk "3  浮游微粒 particle"           "particle|微粒|mote|dust"
chk "4  六节点 感知+代谢"            "代谢"
chk "5  七条边 E1..E7"               "E7|效价.*决策|valence.*decid"
chk "5  消融可点击 click 边"         "ablat|消融"
chk "6  P0..P6 七段"                 "P6"
chk "6  P6 封存 SEALED"              "SEALED|封存|封条"
chk "7  accuracy/complexity 两根"    "complexity"
chk "7  kappa 桥"                    "kappa|κ"
chk "8  岩芯柱五层"                  "岩芯|core.?sample|沉积"
chk "9  族谱 lineage"                "lineage|族谱|谱系"
chk "9  淘汰变暗 cull"               "cull|淘汰"
chk "10 星云 nebula"                 "nebula|星云"
chk "10 疑惑 doubt"                  "doubt|疑惑"
chk "10 暗涡 vortex"                 "vortex|涡"
chk "11 胶囊八项"                    "仲裁"
chk "11 火花线 sparkline"            "spark"
chk "12 L5 teleonomy"                "teleonomy"
chk "13 抽屉 内省流"                 "内省流"
chk "14 徽章 badge"                  "badge"
chk "15 单一 rAF 主循环"             "requestAnimationFrame"
chk "16 响应式 @media"               "@media"

echo
echo "[反模式]（越低越好）"
printf "%-46s" "  setInterval 驱动"
for c in "${cols[@]}"; do printf "%-10s" "$(grep -c 'setInterval' "$c/index.html")"; done; echo
printf "%-46s" "  TODO / 占位"
for c in "${cols[@]}"; do printf "%-10s" "$(grep -Ec 'TODO|FIXME|此处省略' "$c/index.html")"; done; echo
printf "%-46s" "  emoji"
for c in "${cols[@]}"; do printf "%-10s" "$(grep -Eoc '😀|🫧|✨|🐋|💙|🔵|🟢|⚪' "$c/index.html")"; done; echo

echo
echo "[JS 语法]"
for c in "${cols[@]}"; do
  node -e "
const fs=require('fs');const s=fs.readFileSync('$c/index.html','utf8');
const m=[...s.matchAll(/<script>([\s\S]*?)<\/script>/g)].map(x=>x[1]).join('\n');
fs.writeFileSync('_$c.js',m);" 2>/dev/null
  if node --check "_$c.js" 2>/dev/null; then echo "  $c: SYNTAX OK"; else echo "  $c: SYNTAX FAIL"; fi
  rm -f "_$c.js"
done
