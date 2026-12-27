// Use the site's own lyrics tab. Keep its original content intact as a fallback.
function lyricsPanel(){
  let container,host,scroller,observer,watch,resize,rows=[],current=-2,source;
  let followTimer,manual=false,lastSize,lastMode,waiting=false,following=false;
  let frame;
  function reset(){
    if(!host)return;
    clearTimeout(followTimer);resize?.disconnect();cancelAnimationFrame(frame);
    container.removeAttribute('data-ytmr-synced');
    host.remove();
    host=container=source=scroller=null;
    current=-2;rows=[];manual=false;
  }
  function center(smooth){
    if(!host || !prefs.followLine || manual)return;
    const line=rows[Math.max(0,current)]?.line;
    if(!line || !scroller.clientHeight)return;
    cancelAnimationFrame(frame);
    const from=scroller.scrollTop,top=clamp(line.offsetTop+line.offsetHeight/2-scroller.clientHeight*.43,0,scroller.scrollHeight-scroller.clientHeight);
    if(!smooth || !prefs.motion || prefs.lite || Math.abs(top-from)<2){scroller.scrollTop=top;return;}
    const start=performance.now();
    const tick=now=>{
      if(!scroller || manual || !prefs.followLine)return;
      const p=prefs.lite||!prefs.motion?1:clamp((now-start)/390,0,1);
      scroller.scrollTop=from+(top-from)*(1-(1-p)**3);
      if(p<1)frame=requestAnimationFrame(tick);
    };
    frame=requestAnimationFrame(tick);
  }
  function defer(){
    manual=true;clearTimeout(followTimer);cancelAnimationFrame(frame);
    followTimer=setTimeout(()=>{manual=false;center(true);},4500);
  }
  function schedule(){
    if(waiting)return;
    waiting=true;
    requestAnimationFrame(()=>{waiting=false;lyricsRefresh();});
  }
  function mount(box){
    reset();container=box;source=lrc;
    lastSize=prefs.lyricsSize;lastMode=prefs.karaoke;
    host=element(box,'div','',{id:'ytmr-synced'});
    const shadow=host.attachShadow({mode:'closed'});
    element(shadow,'style',`
      :host{display:block;width:100%;height:100%;min-height:0;color:white;font-family:system-ui,"Segoe UI",sans-serif}
      .scroll{position:relative;height:100%;overflow:auto;overscroll-behavior:contain;scrollbar-width:none;box-sizing:border-box;
        padding:0 5% 0 2%;mask-image:linear-gradient(transparent,#000 10%,#000 87%,transparent)}
      .scroll::-webkit-scrollbar{display:none}
      .scroll:before,.scroll:after{content:"";display:block;height:38%}
      .scroll:after{height:54%}
      button{display:block;cursor:pointer;border:0;background:none;text-align:start;color:#ffffff75;
        font:700 var(--size)/1.28 system-ui,"Segoe UI",sans-serif;letter-spacing:-.028em;
        padding:.45em .18em;width:100%;overflow-wrap:anywhere;white-space:pre-wrap;
        transform-origin:left center;transition:color .28s,filter .32s,transform .35s;transform:scale(.94)}
      .blur button:not(:hover,:focus-visible,.close,.active){filter:blur(1.25px)}
      .scroll:hover button{filter:none!important}
      button.close{color:#ffffff92}
      button.active,button:hover,button:focus-visible{color:white;filter:none;transform:scale(1)}
      button:focus-visible{outline:2px solid #cdbfff;outline-offset:-2px;border-radius:12px}
      button.active span{background:linear-gradient(90deg,#fff var(--fill,0%),#ffffff65 var(--fill,0%));background-clip:text;-webkit-background-clip:text;color:transparent}
      small{display:block;color:#aaa4b3;padding:18px 6px;font-size:12px}
      .quiet button{transition:none}
    `);
    scroller=element(shadow,'div','',{class:'scroll',role:'region','aria-label':t('lyrics')});
    scroller.style.setProperty('--size',Math.round(lastSize*1.35)+'px');
    for(const event of ['wheel','touchstart','pointerdown','keydown'])scroller.addEventListener(event,defer,{passive:true});
    scroller.addEventListener('keydown',e=>e.stopPropagation());
    rows=source.map(([stamp,text,timed],index)=>{
      const line=element(scroller,'button','',{type:'button',dir:'auto','data-row':index});
      const pieces=[];
      if(lastMode && timed?.length){
        for(const [at,part] of timed)pieces.push([at,element(line,'span',part)]);
      }else line.textContent=text||'• • •';
      line.onclick=e=>{
        e.stopPropagation();
        const m=media();
        if(source!==lrc || !m || !Number.isFinite(m.duration) || adActive())return;
        manual=false;clearTimeout(followTimer);
        m.currentTime=clamp(stamp-prefs.offset/1000+.01,0,m.duration);
        lyricsRefresh();center(true);
      };
      return {line,pieces};
    });
    element(scroller,'small',lyricsSource);
    box.setAttribute('data-ytmr-synced','');
    resize=new ResizeObserver(()=>center(false));resize.observe(scroller);
  }
  function update(i,time,m){
    const side=document.querySelector('ytmusic-player-page #side-panel');
    if(side!==watch){
      observer?.disconnect();watch=side;
      if(side){
        observer=new MutationObserver(changes=>{
          if(changes.some(c=>c.type==='attributes' && c.target.matches('tp-yt-paper-tab') ||
            c.type==='childList' && !c.target.closest('#ytmr-synced,ytmusic-player-queue') &&
            [...c.addedNodes,...c.removedNodes].some(n=>n.nodeType===1 &&
              (n.matches('ytmusic-tab-renderer,ytmusic-description-shelf-renderer,ytmusic-section-list-renderer,tp-yt-paper-tab') ||
               n.querySelector('ytmusic-description-shelf-renderer')))))schedule();
        });
        observer.observe(side,{subtree:true,childList:true,attributes:true,attributeFilter:['aria-selected']});
      }
    }
    const tab=side?.querySelectorAll('tp-yt-paper-tab')[1];
    const box=side?.querySelector('ytmusic-tab-renderer');
    const selected=tab?.getAttribute('aria-selected')==='true' || tab?.classList.contains('iron-selected');
    if(!selected || !box || !box.querySelector('ytmusic-description-shelf-renderer') || innerHeight<=280){
      reset();return false;
    }
    if(container!==box || !host?.isConnected || source!==lrc || lastSize!==prefs.lyricsSize || lastMode!==prefs.karaoke)mount(box);
    scroller.classList.toggle('blur',prefs.blurLines&&!prefs.lite);
    scroller.classList.toggle('quiet',prefs.lite||!prefs.motion);
    if(following!==prefs.followLine){
      following=prefs.followLine;
      if(following){manual=false;center(true);}
    }
    if(current!==i){
      const was=current;
      for(const j of [was-1,was,was+1]){
        rows[j]?.line.classList.remove('active','close');
        rows[j]?.line.removeAttribute('aria-current');
      }
      current=i;
      rows[i-1]?.line.classList.add('close');rows[i+1]?.line.classList.add('close');
      rows[i]?.line.classList.add('active');rows[i]?.line.setAttribute('aria-current','true');
      center(was!==-2);
    }
    const pieces=rows[i]?.pieces||[];
    for(let k=0;k<pieces.length;k++){
      const [start,span]=pieces[k],end=pieces[k+1]?.[0]??lrc[i+1]?.[0]??m.duration;
      span.style.setProperty('--fill',clamp(100*(time-start)/Math.max(.01,end-start),0,100).toFixed(1)+'%');
    }
    return true;
  }
  return {reset,update};
}
