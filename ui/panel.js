// Use the site's own lyrics tab. Keep its original content intact as a fallback.
function lyricsPanel(){
  let container,host,scroller,observer,watch,resize,rows=[],current=-2,source;
  let followTimer,manual=false,lastSize,lastMode,waiting=false,following=false;
  let frame;
  // YouTube disables Lyrics when its own catalog has no entry. Keep the
  // native tab state intact and expose a separate control only for synced data.
  let fallback;
  function removeFallback(){
    if(!fallback)return;
    const {side,tab,trigger,box,layout,leave}=fallback;
    layout.disconnect();
    for(const type of ['click','keydown','pointerdown'])side.removeEventListener(type,leave,true);
    side.removeAttribute('data-ytmr-position');
    side.removeAttribute('data-ytmr-local');
    tab.removeAttribute('data-ytmr-covered');
    trigger.remove();box.remove();fallback=null;
  }
  function reset(){
    removeFallback();
    observer?.disconnect();watch=null;
    unmount();
  }
  function disabledPanel(side,tab){
    if(fallback?.tab===tab && fallback.trigger.isConnected && fallback.box.isConnected)return fallback;
    removeFallback();
    if(getComputedStyle(side).position==='static')side.setAttribute('data-ytmr-position','');
    const trigger=element(side,'button','',{id:'ytmr-lyrics-tab',type:'button','aria-controls':'ytmr-lyrics-body','aria-expanded':'false'});
    const box=element(side,'div','',{id:'ytmr-lyrics-body',hidden:''});
    function position(){
      const base=side.getBoundingClientRect(),rect=tab.getBoundingClientRect();
      const x=rect.left-base.left+side.scrollLeft,y=rect.top-base.top+side.scrollTop;
      Object.assign(trigger.style,{left:x+'px',top:y+'px',width:rect.width+'px',height:rect.height+'px'});
      box.style.top=(y+rect.height)+'px';
    }
    const layout=new ResizeObserver(position);
    layout.observe(tab);layout.observe(side);
    function show(open){
      box.hidden=!open;
      trigger.setAttribute('aria-expanded',String(open));
      side.toggleAttribute('data-ytmr-local',open);
      schedule();
    }
    function leave(e){
      if(e.type==='keydown' && !['Enter',' '].includes(e.key))return;
      const target=e.target.closest?.('tp-yt-paper-tab');
      if(target && target!==tab && !box.hidden)show(false);
    }
    for(const type of ['click','keydown','pointerdown'])side.addEventListener(type,leave,true);
    trigger.onclick=e=>{e.stopPropagation();fallback.automatic=false;show(true);};
    tab.setAttribute('data-ytmr-covered','');
    position();
    fallback={side,tab,trigger,box,layout,leave};
    return fallback;
  }
  function unmount(){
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
    const from=scroller.scrollTop,top=clamp(line.offsetTop+line.offsetHeight/2-scroller.clientHeight*.36,0,scroller.scrollHeight-scroller.clientHeight);
    if(!smooth || !prefs.motion || prefs.lite || Math.abs(top-from)<2){scroller.scrollTop=top;return;}
    const start=performance.now();
    const tick=now=>{
      if(!scroller || manual || !prefs.followLine)return;
      const p=prefs.lite||!prefs.motion?1:clamp((now-start)/610,0,1);
      scroller.scrollTop=from+(top-from)*(1-(1+7*p)*Math.exp(-7*p)*(1-p));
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
    unmount();container=box;source=lrc;
    lastSize=prefs.lyricsSize;lastMode=prefs.karaoke;
    host=element(box,'div','',{id:'ytmr-synced'});
    const shadow=host.attachShadow({mode:'closed'});
    element(shadow,'style',`
      :host{position:relative;display:block;width:100%;height:100%;min-height:0;color:white;font-family:system-ui,"Segoe UI",sans-serif}
      .scroll{position:relative;height:100%;overflow:auto;overscroll-behavior:contain;scrollbar-width:none;box-sizing:border-box;
        padding:0 5% 0 2%;mask-image:linear-gradient(transparent,#000 10%,#000 87%,transparent)}
      .scroll::-webkit-scrollbar{display:none}
      .scroll:before,.scroll:after{content:"";display:block;height:38%}
      .scroll:after{height:54%}
      button{display:block;cursor:pointer;border:0;background:none;text-align:start;color:#ffffff47;
        font:700 var(--size)/1.28 system-ui,"Segoe UI",sans-serif;letter-spacing:-.028em;
        padding:.45em .18em;width:100%;overflow-wrap:anywhere;white-space:pre-wrap;
        transform-origin:left center;transition:color .28s,filter .32s,transform .35s;transform:scale(1)}
      .blur button:not(:hover,:focus-visible,.close,.active){filter:blur(1.25px)}
      .scroll:hover button{filter:none!important}
      button.backing{font-size:calc(var(--size)*.82);padding-inline-start:1.1em;font-weight:600}
      @keyframes pulse{from{opacity:.45}to{opacity:1}}
      .scroll:not(.quiet) button.active.rest{animation:pulse 1s ease-in-out infinite alternate}
      button.close{color:#ffffff72}
      button.active,button:hover,button:focus-visible{color:white;filter:none;transform:scale(1)}
      button:focus-visible{outline:2px solid #cdbfff;outline-offset:-2px;border-radius:12px}
      button.active span{background:linear-gradient(90deg,#fff calc(var(--fill,0%) - 3%),#ffffff65 calc(var(--fill,0%) + 3%));background-clip:text;-webkit-background-clip:text;color:transparent}
      button.active .singing{text-shadow:0 0 .4em #ffffff42}
      small{display:block;color:#aaa4b3;padding:18px 6px;font-size:12px}
      .quiet button{transition:none}
    `);
    scroller=element(shadow,'div','',{class:'scroll',role:'region','aria-label':t('lyrics')});
    scroller.style.setProperty('--size',Math.round(lastSize*1.35)+'px');
    for(const event of ['wheel','touchstart','pointerdown','keydown'])scroller.addEventListener(event,defer,{passive:true});
    scroller.addEventListener('keydown',e=>e.stopPropagation());
    rows=source.map(([stamp,text,timed],index)=>{
      const line=element(scroller,'button','',{type:'button',dir:'auto','data-row':index});
      if(!text.trim())line.classList.add('rest');
      else if(/^\s*\(.+\)\s*$/.test(text))line.classList.add('backing');
      const pieces=lastMode?lyricPieces(line,source[index],source[index+1]?.[0]??media()?.duration):[];
      if(!pieces.length)line.textContent=text||'• • •';
      line.onclick=e=>{
        e.stopPropagation();
        const m=media();
        if(source!==lrc || !m || !Number.isFinite(m.duration) || adActive())return;
        manual=false;clearTimeout(followTimer);
        m.currentTime=clamp(stamp-lyricOffset()/1000+.01,0,m.duration);
        lyricsRefresh();center(true);
      };
      return {line,pieces};
    });
    element(scroller,'small',lyricsSource);
    if(lyricsSource.endsWith('≈'))element(shadow,'small','≈ '+t('estimate'),{style:'position:absolute;top:0;right:0;padding:4px 8px;background:#111e;border-radius:8px;pointer-events:none'});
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
        observer.observe(side,{subtree:true,childList:true,attributes:true,attributeFilter:['aria-selected','disabled','aria-disabled']});
      }
    }
    const tab=side?.querySelectorAll('tp-yt-paper-tab')[1];
    let box=side?.querySelector('ytmusic-tab-renderer');
    const selected=tab?.getAttribute('aria-selected')==='true' || tab?.classList.contains('iron-selected');
    const disabled=tab && (tab.disabled || tab.hasAttribute('disabled') || tab.getAttribute('aria-disabled')==='true');
    if(disabled && innerHeight>280){
      const alt=disabledPanel(side,tab);
      const label=tab.textContent.trim()||t('lyricsTab');
      if(alt.trigger.textContent!==label)alt.trigger.textContent=label;
      if(alt.box.hidden && selected && (!box || !box.getClientRects().length)){
        box=alt.box;alt.box.hidden=false;alt.automatic=true;
      }else if(alt.automatic && !selected){
        alt.automatic=false;alt.box.hidden=true;
      }
      const expanded=String(selected||!alt.box.hidden);
      if(alt.trigger.getAttribute('aria-expanded')!==expanded)alt.trigger.setAttribute('aria-expanded',expanded);
      if(!alt.box.hidden)box=alt.box;
    }else removeFallback();
    if((!selected && (!fallback || fallback.box.hidden)) || !box || innerHeight<=280){
      unmount();return false;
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
    fillLyrics(pieces,time);
    return pieces;
  }
  return {reset,update};
}
