// 通用交互探针 v2：找到可见的、含 "E1" 的最小可点元素并点击
(function(){
  setTimeout(function(){
    var SKIP={SCRIPT:1,STYLE:1,HTML:1,HEAD:1,BODY:1,TITLE:1,PRE:1};
    var all=[].slice.call(document.querySelectorAll('*'));
    var cand=all.filter(function(e){
      if(SKIP[e.tagName]) return false;
      if(!e.offsetParent && e.tagName!=='BODY') return false;
      var t=(e.textContent||'').trim();
      return e.children.length===0 && t.length<40 && /E1/.test(t);
    });
    var t=cand[0]||null;
    if(t){
      var btn=t.closest('button,[role=button],li,tr,.abl-row,.edge,.toggle,label')||t.parentElement||t;
      btn.click();
    }
    var pre=document.createElement('pre');
    pre.style.cssText='position:fixed;left:0;bottom:0;z-index:2147483647;color:#7FE0B0;background:#000;font:12px monospace;padding:4px 8px;margin:0';
    pre.textContent='PROBE: '+(t?('clicked <'+t.tagName+'> "'+(t.textContent||'').trim().slice(0,24)+'"'):'E1 NOT FOUND');
    document.documentElement.appendChild(pre);
  },1200);
})();
