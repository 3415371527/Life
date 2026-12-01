# 汇总探索性日志（metabolic_capacity_nl）：按 config 求 3-seed 均值。
function parse(line, arr,   n,i,kv,parts) {
  n=split(line, parts, " ")
  for(i=1;i<=n;i++) if (index(parts[i],"=")>0) { split(parts[i],kv,"="); arr[kv[1]]=kv[2] }
}
FNR==1 { f++ }
/^KEY seed=/ { split("", d); parse($0,d); mode[f]=d["mode"]; amp[f]=d["amp"]+0; dec[f]=d["decouple"]+0; noc[f]=d["nocap"]+0; seed[f]=d["seed"]+0 }
/^KEY qmc/  { split("", q); parse($0,q); for(k in q) Q[f,k]=q[k]; esn[f]=(("esn64" in q)?1:0) }
END {
  for (g=1; g<=f; g++) {
    key=sprintf("%s amp=%.2f dec=%d nocap=%d esn=%d", mode[g], amp[g], dec[g], noc[g], esn[g])
    n[key]++
    sp[key]+=Q[g,"sp10"]; sps[key]+=Q[g,"nullshift_sp10"]
    al[key]+=Q[g,"alive"]; als[key]+=Q[g,"nullshift_alive"]
    sm[key]+=Q[g,"summary"]; pt[key]+=Q[g,"p_tot"]
    if (esn[g]) { es[key]+=Q[g,"esn64"]; esn_counts[key]++ }
  }
  printf("%-42s n  sp10   shift99  alive  shift99  summary  p_tot   esn64\n", "config")
  for (key in n) {
    printf("%-42s %d  %.4f %.4f  %.4f %.4f  %.4f  %.4f  %.4f\n", key, n[key],
      sp[key]/n[key], sps[key]/n[key], al[key]/n[key], als[key]/n[key], sm[key]/n[key], pt[key]/n[key],
      (esn_counts[key]>0?es[key]/n[key]:0))
  }
}
