let filterCount=0,skippedCount=0;
const adHosts=['doubleclick.net','googlesyndication.com','googleadservices.com','googletagservices.com'];
function isAdUrl(value){
  try{
    const u=new URL(value,location.origin);
    return adHosts.some(h=>u.hostname===h||u.hostname.endsWith('.'+h)) ||
      ((u.hostname==='youtube.com'||u.hostname.endsWith('.youtube.com')) &&
       /^\/(?:pagead|api\/stats\/ads|ptracking\/ads)(?:\/|$)/.test(u.pathname));
  }catch{return false}
}
if(window.fetch){
  const send=window.fetch;
  window.fetch=function(input,...args){
    if(prefs.filter && isAdUrl(input?.url??input)){
      filterCount++;
      return Promise.resolve(new Response(null,{status:204}));
    }
    const result=Reflect.apply(send,this,[input,...args]);
    return prefs.filter && isPlayerRequest(input?.url??input)?result.then(playerResponse):result;
  };
}
if(window.XMLHttpRequest){
  const open=XMLHttpRequest.prototype.open;
  XMLHttpRequest.prototype.open=function(method,url,...opts){
    observeXHR(this,isPlayerRequest(url));
    if(prefs.filter && isAdUrl(url)){
      filterCount++;
      return Reflect.apply(open,this,['GET','data:text/plain,',...opts]);
    }
    return Reflect.apply(open,this,[method,url,...opts]);
  };
}
let sponsorStatus=t('off'),sponsorId='',segments=[],request,lastAdSkip=0;
async function loadSegments(id){
  request?.abort();segments=[];sponsorId=id;
  if(!prefs.sponsor || !validId(id)){sponsorStatus=prefs.sponsor?t('waiting'):t('off');return;}
  const run=new AbortController();request=run;
  sponsorStatus=t('loading');
  try{
    const digest=await crypto.subtle.digest('SHA-256',new TextEncoder().encode(id));
    const prefix=[...new Uint8Array(digest).slice(0,2)].map(x=>x.toString(16).padStart(2,'0')).join('');
    const categories=prefs.nonMusic?['sponsor','music_offtopic']:['sponsor'];
    const url='https://sponsor.ajay.app/api/skipSegments/'+prefix+'?categories='+encodeURIComponent(JSON.stringify(categories));
    const res=await fetch(url,{credentials:'omit',referrerPolicy:'no-referrer',signal:run.signal});
    if(!res.ok && res.status!==404)throw Error();
    const data=res.status===404?[]:await res.json();
    if(run.signal.aborted)return;
    segments=(data.find(v=>v.videoID===id)?.segments||[]).filter(v=>categories.includes(v.category)&&v.actionType==='skip')
      .map(v=>v.segment).filter(p=>Array.isArray(p)&&p.length===2&&p.every(Number.isFinite)&&p[0]>=0&&p[1]>p[0]);
    sponsorStatus=String(segments.length);
  }catch{if(!run.signal.aborted)sponsorStatus=t('unavailable');}
}
let loopLimit=0,loopRemaining=0;
let timerEnd=0,timerHandle=0,loopA=null,loopB=null,stopOnEnd=false,lastSeek=0;
function sleepTimer(minutes){
  clearTimeout(timerHandle);timerEnd=0;stopOnEnd=minutes===-1;
  if(minutes>0){
    timerEnd=Date.now()+minutes*60000;
    timerHandle=setTimeout(()=>{timerEnd=0;media()?.pause();notice(t('timer')+' ✓');refresh();},minutes*60000);
  }
  refresh();
}
function seekBy(delta){
  const m=media();
  if(m && Number.isFinite(m.duration) && !adActive())m.currentTime=clamp(m.currentTime+delta,0,m.duration);
}
function command(action){
  const m=media();
  const api=controller?.playerApi;
  switch(action){
    case 'play':
      if(!current()?.items?.length && startup.length){resume(Math.max(0,startup.findIndex(t=>t.selected)));return;}
      if(m && !m.paused)m.pause();
      else if(api?.playVideo)api.playVideo();
      else bar()?.querySelector('#play-pause-button')?.click();
      break;
    case 'previous':
    case 'next':{
      const name=action==='next'?'nextVideo':'previousVideo';
      if(api?.[name])api[name]();
      else bar()?.querySelector(action==='next'?'.next-button':'.previous-button')?.click();
      break;
    }
    case 'shuffle':
      if(controller?.queue?.shuffle)controller.queue.shuffle();
      else bar()?.querySelector('.shuffle')?.click();
      break;
    case 'repeat':
      if(current())store.dispatch({type:'SET_REPEAT',payload:modes[(modes.indexOf(current().repeatMode)+1)%3]});
      break;
    case 'a':
      loopRemaining=loopLimit;
      if(m){loopA=m.currentTime;loopB=null;notice('A ✓');}
      break;
    case 'b':
      if(m && loopA!==null && m.currentTime>loopA+.3){loopB=m.currentTime;notice('A–B ✓');}
      else notice('A → B');
      break;
    case 'clear':loopA=loopB=null;notice('A–B · '+t('off'));break;
  }
  refresh();
}
// The live queue may arrive after both play and loadedmetadata.
function syncTrack(){
  const m=media(),id=selection()?.videoId;
  if(!m || !validId(id) || m.readyState<1 || adActive() || id===loadedId)return;
  loadedId=id;loopLimit=loopRemaining=0;loopA=loopB=null;lastPosition=-1;
  lookupVotes(id);loadSegments(id);trackLyrics(id);pointRestore();
  refresh();
}
function updateMedia(m){
  countListen(m);
  adjustFade(m);
  const isAd=adActive();
  handleAdAudio(m,isAd);
  if(isAd){
    if(prefs.skipAds && Date.now()-lastAdSkip>900){
      const btn=document.querySelector('.ytp-skip-ad-button,.ytp-ad-skip-button,.ytp-ad-skip-button-modern');
      if(btn && btn.getClientRects().length && !btn.disabled){
        lastAdSkip=Date.now();btn.click();skippedCount++;
      }
    }
    return;
  }
  const q=current();
  const indexed=renderer(q?.items?.[q?.selectedItemIndex]);
  if(!loadedId || (indexed?.selected && indexed.videoId!==loadedId))syncTrack();
  if(loopA!==null && loopB!==null && m.currentTime>=loopB){
    if(loopRemaining===1){loopA=loopB=null;loopRemaining=loopLimit;}
    else{if(loopRemaining>1)loopRemaining--;m.currentTime=loopA;}
  }
  if(prefs.sponsor && sponsorId===loadedId && Date.now()-lastSeek>1000){
    const hit=segments.find(([a,b])=>m.currentTime>=a && m.currentTime<b-.1 && b<=m.duration+.2);
    if(hit){lastSeek=Date.now();m.currentTime=hit[1];notice('SponsorBlock · '+t('skip'));}
  }
  savePosition();refresh('progress');
}
function initPlayback(){
  discordInfo();window.addEventListener('ytmr-discord',()=>{discordLast='';discordInfo();});
  window.addEventListener('pagehide',()=>{if(discordOn)window.__TAURI_INTERNALS__.invoke('discord_activity',{title:'',artist:'',cover:'',duration:0,position:0}).catch(()=>{});});
  readSharing();window.addEventListener("ytmr-sharing",readSharing);
  syncTrack();
  watchAdState();
  document.addEventListener('yt-navigate-finish',watchAdState);
  for(const action of ['play','next','previous'])window.addEventListener('ytmr-'+action,()=>command(action));
  document.addEventListener('dblclick',e=>{
    if(!prefs.dbl || !e.target.closest?.('ytmusic-player-bar .image'))return;
    e.preventDefault();command('play');
  },true);
  document.addEventListener('keydown',e=>{
    if(!prefs.chords || e.altKey || e.ctrlKey || e.metaKey || e.target?.isContentEditable ||
      e.target?.matches?.('input,textarea,select,[role=textbox]') || !e.shiftKey)return;
    const keys={KeyM:()=>{if(!e.repeat)toggleMute()},ArrowRight:()=>seekBy(prefs.seek),ArrowLeft:()=>seekBy(-prefs.seek),
      ArrowUp:()=>volumeBy(prefs.step),ArrowDown:()=>volumeBy(-prefs.step),
      KeyR:()=>command('repeat'),KeyS:()=>command('shuffle'),KeyA:()=>command('a'),KeyB:()=>command('b'),KeyX:()=>command('clear')};
    const run=keys[e.code];if(run){e.preventDefault();e.stopPropagation();run();}
  },true);
  document.addEventListener('copy',e=>{
    if(!e.clipboardData)return;
    const str=window.getSelection()?.toString().trim();
    if(!str)return;
    const next=cleanShare(str);
    if(next===str)return;
    e.clipboardData.setData('text/plain',next);e.preventDefault();
  });
  window.addEventListener('pagehide',()=>savePosition(true));
  for(const name of ['timeupdate','ratechange','seeked','loadedmetadata','play','pause','ended','volumechange','durationchange']){
    document.addEventListener(name,e=>{
      const m=e.target;
      if(!(m instanceof HTMLMediaElement)||m!==media())return;
      if(name==='loadedmetadata'){watchAdState();adjustFade(m);}
      if(name==='ended'&&!adActive())listen=null;
      if(name==='pause'&&listen)listen.at=null;
      if(name!=='timeupdate'||discordOn||askDiscord)sendDiscord(['seeked','ratechange','durationchange'].includes(name));
      if(name==='timeupdate'){updateMedia(m);return;}
      const ad=adActive();
      handleAdAudio(m,ad);
      if(ad)return;
      if(name==='loadedmetadata' || name==='play'){
        syncTrack();
        if(prefs.volume && name==='loadedmetadata'){
          const v=read('volume',null);
          if(Number.isFinite(v) && v>=0 && v<=1)m.volume=v;
        }
        if(prefs.speed!==100)m.playbackRate=prefs.speed/100;
        pointRestore();
      }
      if(name==='volumechange' && prefs.volume && !m.muted)write('volume',m.volume);
      if(name==='pause')savePosition(true);
      if(name==='ended' && (stopOnEnd||prefs.endPause)){
        stopOnEnd=false;
        const pause=()=>{media()?.pause();document.removeEventListener('play',pause,true)};
        document.addEventListener('play',pause,true);
        setTimeout(()=>document.removeEventListener('play',pause,true),4000);
      }
      refresh();
    },true);
  }
}
