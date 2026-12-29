// Use the site's own lyrics tab. Keep its original content intact as a fallback.
function lyricsPanel(){
  let container,host,scroller,observer,watch,resize,rows=[],current=-2,source;
  let followTimer,manual=false,lastSize,lastMode,waiting=false,following=false;
  let frame,rangeKey,lit=new Set();
  // YouTube disables Lyrics when its own catalog has no entry. Keep the
  // native tab state intact and expose a separate control only for synced data.
  let fallback;
  let stage,keepStage=false;
  function studio(shadow){
    const open=element(shadow,'button','Studio ↗',{type:'button',class:'studioOpen'});
    const dialog=element(shadow,'dialog','',{class:'studio','aria-label':'Studio'});
    const left=element(dialog,'section');
    const art=element(left,'img','',{alt:'',referrerpolicy:'no-referrer'});
    const title=element(left,'strong'),artist=element(left,'div');
    const slot=element(dialog,'article');
    const controls=element(dialog,'footer');
    const seek=element(controls,'input','',{type:'range',min:0,max:1000,'aria-label':t('player')});
    seek.oninput=()=>{const m=media();if(m&&Number.isFinite(m.duration)&&!adActive())m.currentTime=m.duration*seek.valueAsNumber/1000};
    const stamp=element(controls,'output');
    button(controls,t('prev'),()=>command('previous'),'previous',true);
    const play=button(controls,t('toggle'),()=>command('play'),'play',true);
    button(controls,t('next'),()=>command('next'),'next',true);
    const repeat=button(controls,t('repeat'),()=>command('repeat'),'loop',true);
    const volume=element(controls,'input','',{type:'range',min:0,max:100,'aria-label':t('volTitle')});
    volume.oninput=()=>setLevel(volume.valueAsNumber,volume);
    const close=element(dialog,'button','×',{type:'button',class:'exit','aria-label':t('close')});
    const clock=s=>Math.floor(s/60)+':'+String(Math.floor(s%60)).padStart(2,'0');
    const syncMarks=moments(left,clock);
    const align=element(left,'button',syncPoints.length?t('offset')+' · '+syncPoints.length+' ×':'Shift + '+t('offset'),{class:'align',type:'button'});
    align.title=t('tapAlign');
    align.onclick=()=>{if(syncPoints.length)anchorLine(null);else align.textContent=t('tapAlign')};
    let lastSrc,lastPaused;
    function sync(m){
      if(!dialog.open||!m)return;
      syncMarks();
      const track=selection();
      const name=track?.title?.runs?.[0]?.text||bar()?.querySelector('.title')?.textContent?.trim()||'YouTube Music';
      if(title.textContent!==name)title.textContent=name;
      const by=track?.shortBylineText?.runs?.[0]?.text||'';
      if(artist.textContent!==by)artist.textContent=by;
      const src=bar()?.querySelector('img.image,.image img')?.currentSrc||'';
      if(src!==lastSrc){
        lastSrc=src;
        art.hidden=!/^https:\/\/(?:[\w-]+\.)*(?:ggpht\.com|googleusercontent\.com|ytimg\.com)\//.test(src);
        if(!art.hidden){art.src=src;dialog.style.setProperty('--art','url('+JSON.stringify(src)+')')}
        else dialog.style.removeProperty('--art');
      }
      if(lastPaused!==m.paused){lastPaused=m.paused;play.replaceChildren();icon(play,m.paused?'play':'pause')}
      repeat.classList.toggle('on',Boolean(store?.getState()?.queue?.repeatMode&&store.getState().queue.repeatMode!=='NONE'));
      if(Number.isFinite(m.duration)&&m.duration>0){
        if(!seek.matches(':active'))seek.value=1000*m.currentTime/m.duration;
        const text=clock(m.currentTime)+' / '+clock(m.duration);
        if(stamp.textContent!==text)stamp.textContent=text;
      }
      if(!volume.matches(':active'))volume.value=volumeLevel(m);
    }
    function enter(){
      if(!dialog.isConnected||dialog.open)return;
      keepStage=true;slot.append(scroller);dialog.showModal();sync(media());center(false);
    }
    open.onclick=enter;
    close.onclick=()=>dialog.close();
    dialog.onclose=()=>{
      if(!dialog.isConnected)return;
      keepStage=false;shadow.insertBefore(scroller,open);center(false);open.focus();
    };
    dialog.onkeydown=e=>{e.stopPropagation();if(e.code==='Space'&&e.target===dialog){e.preventDefault();command('play')}};
    art.onwheel=e=>{if(prefs.coverWheel&&e.deltaY&&!e.ctrlKey){e.preventDefault();e.stopPropagation();volumeBy(Math.sign(e.deltaY)*(prefs.reverseWheel?1:-1)*prefs.step,art)}};
    if(keepStage)enter();
    return {sync};
  }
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
    host.remove();stage=null;
    host=container=source=scroller=null;
    current=-2;rows=[];manual=false;lit.clear();
  }
  function center(smooth){
    if(!host || !prefs.followLine || manual)return;
    let anchor=Math.max(0,current);
    while(anchor>0&&source[anchor-1][0]===source[anchor][0])anchor--;
    const line=rows[anchor]?.line;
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
        transform-origin:left center;transition:color .54s,filter .32s,transform .35s;transform:scale(1)}
      .blur button:not(:hover,:focus-visible,.close,.active){filter:blur(1.25px)}
      .scroll:hover button{filter:none!important}
      button.backing{font-size:calc(var(--size)*.82);padding-inline-start:1.1em;font-weight:600}
      @keyframes pulse{from{opacity:.45}to{opacity:1}}
      .scroll:not(.quiet) button.active.rest{animation:pulse 1s ease-in-out infinite alternate}
      button.close{color:#ffffff72}
      button.active,button:hover,button:focus-visible{color:white;filter:none;transform:scale(1)}
      button:focus-visible{outline:2px solid #cdbfff;outline-offset:-2px;border-radius:12px}
      button.active span{background:linear-gradient(90deg,#fff calc(var(--fill,0%) - 3%),#ffffff65 calc(var(--fill,0%) + 3%));background-clip:text;-webkit-background-clip:text;color:transparent}
      button.active .singing{text-shadow:0 0 .38em #ffffff48;position:relative;top:var(--rise,0em)}
      button[data-range]{box-shadow:inset 3px 0 #87d8db;border-radius:3px;padding-inline-start:.55em}
      @keyframes settle{from{opacity:0;translate:0 12px}to{opacity:1;translate:0 0}}
      .scroll:not(.quiet) button.enter{animation:settle .54s cubic-bezier(.2,.7,.15,1) var(--lag,0s) both}
      small{display:block;color:#aaa4b3;padding:18px 6px;font-size:12px}
      .studioOpen,.exit,.studio footer button{position:absolute;width:auto;top:7px;right:8px;background:#171a24e8;color:#ecf2ff;border:1px solid #ffffff25;border-radius:24px;font:600 13px system-ui;padding:7px 13px;z-index:2}
      .studio{position:fixed;inset:0;box-sizing:border-box;width:100vw;height:100vh;max-width:none;max-height:none;overflow:hidden;border:0;margin:0;padding:5vh 5vw 0;background:#111521;color:white;isolation:isolate}
      .studio[open]{display:grid;grid-template-columns:38% 55%;column-gap:7%;grid-template-rows:minmax(0,1fr) 86px}
      .studio:before{content:"";position:absolute;inset:-12%;z-index:-1;background:var(--art,linear-gradient(125deg,#385488,#291948)) center/cover;filter:blur(82px) saturate(1.4) brightness(.42)}
      .studio section{align-self:center;min-width:0;color:#ffffffae;font:500 16px/1.35 system-ui}
      .studio section img{width:min(100%,46vh);aspect-ratio:1;object-fit:cover;border-radius:17px;box-shadow:0 20px 60px #0006}
      .studio strong{display:block;font:700 clamp(18px,2.1vw,34px)/1.25 system-ui;letter-spacing:-.03em;color:white;margin:20px 0 6px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
      .studio article{min-height:0;min-width:0}
      .studio .scroll{--size:clamp(24px,3.25vw,58px)!important}
      .studio footer{grid-column:1/-1;position:relative;display:flex;align-items:center;justify-content:center;gap:20px}
      .studio footer button{position:static;display:grid;place-items:center;border:none;background:transparent;padding:9px}
      .studio footer button:hover,.studio footer button.on{background:#ffffff25}
      .studio svg{width:24px;height:24px;stroke:currentColor;stroke-width:1.7;fill:none;stroke-linejoin:round}
      .studio footer button:nth-of-type(2){background:white;color:#171a24;padding:13px}
      .studio footer button:nth-of-type(2) svg{fill:currentColor}
      .studio input{position:absolute;accent-color:#b9d6ff;cursor:pointer;margin:0}
      .studio input:first-child{top:-8px;width:100%;left:0}
      .studio input:last-child{right:0;width:16%}
      .studio output{position:absolute;left:0;font:600 14px system-ui;color:#ffffffbe;font-variant-numeric:tabular-nums}
      @media(max-width:440px){.studio output{display:none}}
      @media(max-width:760px){
        .studio[open]{grid-template-columns:100%;grid-template-rows:74px minmax(0,1fr) 70px;padding:2vh 4vw 0}
        .studio section{padding-right:54px;font-size:13px}
        .studio section img{float:left;width:56px;margin-right:12px;border-radius:9px}
        .studio strong{margin:0 0 4px}
        .studio footer{gap:5px}
        .studio footer input:last-child{width:16vw}
      }
      .studio .align{font:500 12px system-ui;color:#ffffffad;width:auto;padding:6px 0;letter-spacing:0}
      .studio .moments{font:500 13px system-ui;margin-top:12px}
      .studio .moments :is(.actions,.times,.times>div){display:flex;align-items:center;gap:6px}
      .studio .times{overflow-x:auto;scrollbar-width:thin;max-width:100%;margin-bottom:8px}
      .studio .times>div{flex:none;background:#ffffff14;border-radius:12px}
      .studio .moments button,.studio .moments select{color:#f5f6ff;font:inherit;white-space:nowrap;width:auto;background:transparent;border-radius:12px;padding:7px 10px;border:none;cursor:pointer;color-scheme:dark}
      .studio .moments select option{background:#161828}
      .studio .moments .actions>*{background:#ffffff15}
      .studio .moments button:hover{background:#ffffff2d}
      .studio .moments [hidden]{display:none}
      .studio section{max-height:100%;overflow:auto;scrollbar-width:thin}
      @media(max-width:760px){.studio[open]{grid-template-rows:140px minmax(0,1fr) 70px}.studio .moments{clear:both;padding-top:4px}.studio section{padding-right:8px}.studio strong{padding-right:54px}}
      .studio .exit{top:16px;right:18px;font-size:20px}
      .studio:not(:has(.quiet)) section{animation:settle .5s ease-out both}
      .studio:has(.quiet):before{background:#131620;filter:none}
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
      const end=rowEnd(source,index,media()?.duration);
      const pieces=lastMode?lyricPieces(line,source[index],end):[];
      if(!pieces.length)line.textContent=text||'• • •';
      line.oncontextmenu=e=>{
        const m=media();
        if(source!==lrc || !m || !Number.isFinite(m.duration) || adActive())return;
        e.preventDefault();e.stopPropagation();
        const a=clamp(stamp-lyricOffset()/1000,0,m.duration);
        const b=clamp(end-lyricOffset()/1000,0,m.duration);
        if(loopB!==null){loopA=loopB=null;notice('A–B · '+t('off'));}
        else if(loopA===null || b<=loopA+.05){loopA=a;notice('A ✓');}
        else{loopRemaining=loopLimit;loopB=b;m.currentTime=loopA;notice('A–B ✓');}
        manual=false;clearTimeout(followTimer);lyricsRefresh();
      };
      line.title='Shift + '+t('offset');
      line.onclick=e=>{
        if(e.shiftKey){e.preventDefault();e.stopPropagation();anchorLine(index);return}
        e.stopPropagation();
        const m=media();
        if(source!==lrc || !m || !Number.isFinite(m.duration) || adActive())return;
        manual=false;clearTimeout(followTimer);
        m.currentTime=clamp(stamp-lyricOffset()/1000+.01,0,m.duration);
        lyricsRefresh();center(true);
      };
      return {line,pieces,end};
    });
    element(scroller,'small',lyricsSource);
    if(lyricsSource.endsWith('≈'))element(shadow,'small','≈ '+t('estimate'),{style:'position:absolute;top:0;left:0;padding:4px 8px;background:#111e;border-radius:8px;pointer-events:none'});
    box.setAttribute('data-ytmr-synced','');
    stage=studio(shadow);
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
      keepStage=false;unmount();return false;
    }
    if(container!==box || !host?.isConnected || source!==lrc || lastSize!==prefs.lyricsSize || lastMode!==prefs.karaoke){
      mount(box);rangeKey=null;
      if(prefs.motion&&!prefs.lite){
        rows.slice(Math.max(0,i-2),Math.max(0,i)+7).forEach(({line},n)=>{
          line.style.setProperty('--lag',n*42+'ms');line.classList.add('enter');
          line.addEventListener('animationend',()=>line.classList.remove('enter'),{once:true});
        });
      }
    }
    const key=[loopA,loopB,lyricOffset()].join('/');
    if(key!==rangeKey){
      rangeKey=key;
      rows.forEach(({line},n)=>{
        const at=Math.max(0,source[n][0]-lyricOffset()/1000);
        line.toggleAttribute('data-range',loopA!==null&&at>=loopA&&(loopB===null?at===loopA:at<loopB));
      });
    }
    stage?.sync(m);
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
    const visible=new Set(), pieces=[];
    // Simultaneous parts must keep independent clocks even after the next start.
    for(let j=i;j>=Math.max(0,i-12);j--){
      if(time>=rows[j].end||time<source[j][0])continue;
      visible.add(j);
      if(!lit.has(j)||!rows[j].line.classList.contains('active'))rows[j].line.classList.add('active');
      pieces.push(...rows[j].pieces);
    }
    for(const j of lit)if(!visible.has(j))rows[j].line.classList.remove('active');
    if(i>=0&&!visible.has(i))rows[i].line.classList.remove('active');
    lit=visible;
    fillLyrics(pieces,time);
    return pieces;
  }
  return {reset,update};
}
