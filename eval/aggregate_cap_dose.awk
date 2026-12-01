# 聚合 cap-dose 主实验日志：主判据 = sp10 Δ_debias 的 8-seed 精确符号翻转检验。
function parse(line, arr,   n,i,kv,parts) {
  n=split(line, parts, " ")
  for(i=1;i<=n;i++) if (index(parts[i],"=")>0) { split(parts[i],kv,"="); arr[kv[1]]=kv[2] }
}
function abs(x){ return x<0?-x:x }
function comb(n,k,   i,r){ r=1; for(i=1;i<=k;i++) r=r*(n-k+i)/i; return r }
FNR==1 { f++; split("", dr); split("", dt); split("", dp) }
/^DIAG ref:/  { split("", dr); parse($0, dr) }
/^DIAG test:/ { split("", dt); parse($0, dt) }
/^PCA cum@10=/ { split("", dp); parse($0, dp) }
/^KEY / {
  split("", kk); parse($0, kk)
  for (k in kk) K[f,k]=kk[k]
  satr[f]=dr["sat"]+0; satt[f]=dt["sat"]+0
  atr_r[f]=dr["alive_tr"]+0; ate_r[f]=dr["alive_te"]+0
  atr_t[f]=dt["alive_tr"]+0; ate_t[f]=dt["alive_te"]+0
  cum10[f]=dp["cum@10"]+0; cres[f]=dp["conv_res"]+0
}
END {
  nt=0; ns=0
  for (g=1; g<=f; g++) {
    if (! ((g,"seed") in K)) continue
    seed=K[g,"seed"]+0; cre=K[g,"cap_ref"]+0; cte=K[g,"cap_test"]+0
    if (seed==7) { printf("NOTE: excluding pilot seed 7 from official aggregate\n"); continue }
    if (abs(cte-cre) < 1e-12) { ns++; sseed[ns]=seed; sdlt[ns]=K[g,"delta_debias_sp10"]+0; continue }
    nt++; D[nt]=K[g,"delta_debias_sp10"]+0; S[nt]=seed; G[nt]=g
  }

  printf("=== cap-dose aggregate: %d treatment runs, %d self-pair runs ===\n", nt, ns)
  printf("seed   cap   d_debias_sp10  qmc_q   qmcT    nullmean  nullmeanT shift99_ref shift99T  d_p_tot  d_summary3  p_perm  p_shift  z\n")
  for (i=1; i<=nt; i++) {
    g=G[i]
    printf("%-6d %-5.2f %-14.5f %-7.4f %-7.4f %-9.4f %-9.4f %-11.4f %-9.4f %-8.4f %-11.4f %-7.4f %-8.4f %-6.2f\n",
      S[i], K[g,"cap_test"], D[i], K[g,"qmc_sp10"], K[g,"qmcT_sp10"],
      K[g,"nullmean_sp10"], K[g,"nullmeanT_sp10"], K[g,"shift99_sp10"], K[g,"shift99T_sp10"],
      K[g,"delta_p_tot"], K[g,"delta_summary3"], K[g,"p_perm_sp10"], K[g,"p_shift_sp10"], K[g,"z_sp10"])
  }

  if (nt>0) {
    mean=0; for(i=1;i<=nt;i++) mean+=D[i]; mean/=nt
    sd=0; for(i=1;i<=nt;i++) sd+=(D[i]-mean)^2
    sd=(nt>1)?sqrt(sd/(nt-1)):0
    pos=0; for(i=1;i<=nt;i++) if (D[i]>0) pos++
    # 预注册绑定的符号计数检验：p = P(Bin(n,0.5) >= pos) = Σ_{k=pos..n} C(n,k)/2^n
    pflip=0; for (k=pos; k<=nt; k++) pflip+=comb(nt,k)
    pflip/=2^nt
    tstat=(sd>0)?mean/(sd/sqrt(nt)):0
    printf("\n--- PRIMARY sp10 Delta_debias (n=%d) ---\n", nt)
    printf("mean=%.5f sd=%.5f positive=%d/%d sign_flip_p=%.4f paired_t=%.2f\n", mean, sd, pos, nt, pflip, tstat)
    verdict=(pflip<0.05 && mean>0 && pos>=7)?"SUPPORT_H_cap":"NOT_SUPPORTED"
    printf("PRIMARY VERDICT=%s (rule: p<0.05 & mean>0 & >=7/8 positive)\n", verdict)

    # 次级（仅描述）
    pm=0; tm=0; pp=0; tp=0
    for(i=1;i<=nt;i++){ g=G[i]; pm+=K[g,"delta_p_tot"]; if(K[g,"delta_p_tot"]>0)pp++; tm+=K[g,"delta_summary3"]; if(K[g,"delta_summary3"]>0)tp++ }
    printf("S1 p_tot mean_delta=%.5f positive=%d/%d (definitionally coupled to cap; descriptive only)\n", pm/nt, pp, nt)
    printf("S1 summary3 mean_delta=%.5f positive=%d/%d (contains alive; descriptive only, no interpretation)\n", tm/nt, tp, nt)

    # 同尺度
    rr=0; rt=0
    for(i=1;i<=nt;i++){ g=G[i]
      da=K[g,"shift99_sp10"]-K[g,"nullmean_sp10"]; db=K[g,"shift99T_sp10"]-K[g,"nullmeanT_sp10"]
      rr+=(da!=0)?(K[g,"qmc_sp10"]-K[g,"nullmean_sp10"])/da:0
      rt+=(db!=0)?(K[g,"qmcT_sp10"]-K[g,"nullmeanT_sp10"])/db:0
    }
    printf("same-scale (obs-nullmean)/(shift99-nullmean): ref=%.2f test=%.2f (mean)\n", rr/nt, rt/nt)

    # K0 仪器
    v=0
    for(i=1;i<=nt;i++){ g=G[i]
      if (satt[g]-satr[g] < 0.10) { printf("K0 FAIL seed %d: sat diff=%.3f\n", S[i], satt[g]-satr[g]); v++ }
      if (atr_r[g]>0 && abs(ate_r[g]-atr_r[g])/atr_r[g] >= 0.15) { printf("K0 FAIL seed %d: ref alive drift\n", S[i]); v++ }
      if (atr_t[g]>0 && abs(ate_t[g]-atr_t[g])/atr_t[g] >= 0.15) { printf("K0 FAIL seed %d: test alive drift\n", S[i]); v++ }
      if (cres[g] > 0.05) { printf("K0 FAIL seed %d: PCA conv_res=%.3g\n", S[i], cres[g]); v++ }
      if (K[g,"qmc_taps"] > 0.005 || abs(K[g,"delta_taps"]) > 1e-9) { printf("K0 FAIL seed %d: taps control\n", S[i]); v++ }
      if (abs(K[g,"delta_lr"]) > 1e-9 || K[g,"qmc_lr"] > (K[g,"shift99_lr"]>0.01?K[g,"shift99_lr"]:0.01)) { printf("K0 FAIL seed %d: lr control\n", S[i]); v++ }
    }
    smax=0
    for(j=1;j<=ns;j++){ if (abs(sdlt[j])>smax) smax=abs(sdlt[j]); if (abs(sdlt[j]) > 0.005) { printf("K0 FAIL self-pair seed %d: |Delta_debias|=%.5f\n", sseed[j], abs(sdlt[j])); v++ } }
    printf("K0 instrument: %s (%d violations; self-pair max|d|=%.5f)\n", (v==0?"PASS":"FAIL"), v, smax)

    # 辅助纯报告：两臂各自 vs shift_p99
    ar=0; at=0
    for(i=1;i<=nt;i++){ g=G[i]; if(K[g,"qmc_sp10"]>K[g,"shift99_sp10"]) ar++; if(K[g,"qmcT_sp10"]>K[g,"shift99T_sp10"]) at++ }
    printf("AUX (report only): ref>shift99 %d/%d, test>shift99 %d/%d\n", ar, nt, at, nt)
    if (ar<((nt+1)/2) || at<((nt+1)/2)) printf("NOTE: absolute per-arm capacity NOT established; relative-order wording only.\n")
  }
}
