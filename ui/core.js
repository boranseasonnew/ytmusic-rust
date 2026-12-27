'use strict';
if (window !== top || location.origin !== 'https://music.youtube.com') return;
const key='ytmrust.v1.';
let storageError=false;
function read(k, fallback) {
  try {return JSON.parse(localStorage.getItem(key+k)) ?? fallback;} catch {return fallback;}
}
function write(k,v) {
  try {
    if(v===null) localStorage.removeItem(key+k);
    else localStorage.setItem(key+k,JSON.stringify(v));
    return true;
  } catch { storageError=true; return false; }
}
function pickLocale(value){
  const base=String(value).toLowerCase().split(/[-_]/)[0];
  return Object.hasOwn(languages,base)?base:'en';
}
let choice=read('language','auto');
if(!Object.hasOwn(languages,choice)) choice='auto';
let language=pickLocale(choice==='auto'?deviceLanguage:choice);
function t(id){return languages[language][id]??languages.en[id]??id;}
const defaults={
  spin:false,trackOffset:false,discordArt:true,discordTime:true,discordClean:false,
  motion:true,ryd:false,ratio:false,fade:0,noGradient:false,hideRatings:false,
  glassMenu:true,dim:55,menuBlur:22,menuOpacity:84,hideHome:false,hideExplore:false,hideLibrary:false,
  hideUpgrade:true,hideCast:false,noRows:false,noGrid:false,shareYT:false,startPage:0,
  coverWheel:true,volumeHud:true,middleMute:true,reverseWheel:false,
  glass:true, blur:28, radius:34, opacity:76, width:94, plain:false, lite:false, round:true, glow:false,dynamic:false,
  repeat:true, queue:false, position:true, shuffle:true, volume:true, speed:100, wheel:false, step:5, seek:10,
  ads:true, filter:true, skipAds:true, quietAds:true, sponsor:false, nonMusic:false, hideVideo:false,
  estimate:true,onlineLyrics:false,karaoke:true,offset:0,nearby:true,floatingLyrics:false,followLine:true,blurLines:false,
  compact:false, sidebar:false, noShorts:false, noPodcasts:false, focus:false, cleanLinks:false,
  chords:true, lyrics:false, lyricsSize:20, minimal:false, autoresume:false,
  dbl:false, endPause:false, accent:270,dock:false,mono:false,balance:0
};
const limits={offset:[-5000,5000],blur:[0,48],radius:[0,48],opacity:[30,100],width:[80,100],speed:[50,200],step:[1,20],seek:[2,60],lyricsSize:[14,40],balance:[-100,100],accent:[0,360]};
Object.assign(limits,{fade:[0,10],dim:[0,90],menuBlur:[0,48],menuOpacity:[30,100],startPage:[0,2]});
function settings(raw) {
  const out={...defaults};
  for(const k of Object.keys(defaults)){
    const v=raw?.[k];
    if(typeof v!==typeof defaults[k])continue;
    if(limits[k] && (!Number.isInteger(v)||v<limits[k][0]||v>limits[k][1])) continue;
    out[k]=v;
  }
  return out;
}
const prefs=settings(read('prefs',{}));
const modes=['NONE','ALL','ONE'];
const validId=id=>typeof id==='string' && /^[\w-]{11}$/.test(id);
const offsets=new Map();
const storedOffsets=read('offsets',[]);
if(Array.isArray(storedOffsets))for(const pair of storedOffsets.slice(-200)){
  if(Array.isArray(pair)&&validId(pair[0])&&Number.isInteger(pair[1])&&Math.abs(pair[1])<=5000)offsets.set(pair[0],pair[1]);
}
const lyricOffset=()=>prefs.trackOffset?(offsets.get(loadedId)??0):prefs.offset;
const renderer=i=>i?.playlistPanelVideoRenderer ?? i?.playlistPanelVideoWrapperRenderer?.primaryRenderer?.playlistPanelVideoRenderer;
const media=()=>document.querySelector('#movie_player video,ytmusic-player video,video,audio');
const bar=()=>document.querySelector('ytmusic-player-bar');
const current=()=>store?.getState()?.queue;
function selection(q=current()){
  const row=renderer(q?.items?.[q?.selectedItemIndex]);
  if(row?.selected)return row;
  for(const item of q?.items||[]){
    const view=renderer(item);
    if(view?.selected)return view;
  }
}
const adActive=()=>!!(store?.getState()?.player?.adPlaying || document.querySelector('.ad-showing,.ad-interrupting'));
const clamp=(v,min,max)=>Math.min(max,Math.max(min,v));
let active=false,store,controller,previous,restored=false,ready=false,shuffleRestored=false;
let refresh=()=>{},notice=()=>{};
let startup=read('queue',[]);
if(!prefs.queue || !Array.isArray(startup)) startup=[];
startup=startup.filter(x=>validId(x?.id)&&typeof x.title==='string');
let savedPoint=read('point',null);
let pending=null, lastPosition=-1, loadedId='', lastItems=null, lastSelected=null,protectedItems=null;
const extract=q=>q.items.map(renderer).filter(v=>validId(v?.videoId)).map(v=>({
  id:v.videoId,title:String(v.title?.runs?.map(r=>r.text).join('')||v.videoId).slice(0,300),
  artist:String(v.shortBylineText?.runs?.map(r=>r.text).join('')||'').slice(0,200),selected:!!v.selected
}));
function queueSave(q){
  if(!prefs.queue || pending || !q?.items?.length || lastItems===q.items || protectedItems===q.items) return;
  const list=extract(q);
  if(!list.length)return;
  if(write('queue',list)){
    lastItems=q.items;
    lastSelected=list.find(t=>t.selected)?.id;
  }
}
function savePosition(force=false){
  if(!prefs.queue || !prefs.position || pending || !validId(lastSelected)) return;
  const m=media();
  if(!m || adActive() || !Number.isFinite(m.currentTime) || m.readyState<1) return;
  const seconds=Math.floor(m.currentTime);
  if(force || Math.abs(seconds-lastPosition)>=5){
    lastPosition=seconds;
    write('point',{id:lastSelected,seconds});
  }
}
function pointRestore(){
  const m=media();
  if(!m || !prefs.position || !savedPoint || savedPoint.id!==lastSelected || adActive())return;
  if(Number.isFinite(m.duration) && m.duration>0){
    if(savedPoint.seconds>0 && savedPoint.seconds<m.duration-3) m.currentTime=savedPoint.seconds;
    savedPoint=null;
  }
}
// Only queue identifiers and display metadata are persisted. Rebuild rows using the site's queue service.
async function lookup(ids){
  // The desktop queueAddEndpoint silently discards a multi-ID queueTarget.
  // Ask for public renderers in batches, without sending the user's credentials.
  const version=window.ytcfg?.get?.('INNERTUBE_CLIENT_VERSION');
  if(ids.length>1 && typeof version==='string'){
    const res=await fetch('/youtubei/v1/music/get_queue?prettyPrint=false',{
      method:'POST',credentials:'omit',referrerPolicy:'no-referrer',
      headers:{'Content-Type':'application/json'},
      body:JSON.stringify({context:{client:{clientName:'WEB_REMIX',clientVersion:version}},videoIds:ids})
    });
    if(!res.ok)return [];
    return ((await res.json()).queueDatas||[]).map(v=>v.content).filter(v=>validId(renderer(v)?.videoId));
  }
  const app=document.querySelector('ytmusic-app');
  const replies=[];
  const target=ids.length===1?{videoId:ids[0]}:{videoIds:ids};
  app.dispatchEvent(new CustomEvent('yt-action',{bubbles:true,composed:true,detail:{
    actionName:'yt-service-request',args:[app,{queueAddEndpoint:{queueTarget:target}}],
    optionalAction:false,returnValue:replies
  }}));
  const answer=await replies[0]?.ajaxPromise;
  return (answer?.data?.queueDatas||[]).map(v=>v.content).filter(v=>validId(renderer(v)?.videoId));
}
async function restoreRows(job){
  try{
    if(job.list.length){
      const ids=[...new Set(job.list.map(t=>t.id))].filter(id=>id!==job.id);
      const found=new Map();
      for(let i=0;i<ids.length;i+=40){
        if(pending!==job)return;
        const batch=ids.slice(i,i+40);
        const rows=await lookup(batch).catch(()=>[]);
        for(const row of rows) found.set(renderer(row).videoId,row);
      }
      const missing=ids.filter(id=>!found.has(id) && id!==job.id);
      if(missing.length>30)throw Error('batch');
      for(const id of missing){
        if(pending!==job)return;
        const row=(await lookup([id])).find(v=>renderer(v).videoId===id);
        if(!row)throw Error('unavailable');
        found.set(id,row);
      }
      const q=current();
      const at=q.items.findIndex(i=>renderer(i)?.selected && renderer(i)?.videoId===job.id);
      if(pending!==job || at<0 || !sameOrder(job.items,q.items))throw Error('changed');
      found.set(job.id,q.items[at]);
      const items=job.list.map(t=>{
        const row=structuredClone(found.get(t.id));
        renderer(row).selected=false;
        return row;
      });
      // Keep the active row and its playback context intact.
      for(let i=q.items.length-1;i>=0;i--) if(i!==at) store.dispatch({type:'REMOVE_ITEM',payload:i});
      function insert(rows,index){
        if(rows.length)store.dispatch({type:'ADD_ITEMS',payload:{index,items:rows,shouldAssignIds:true,
          nextQueueItemId:current().nextQueueItemId,shuffleEnabled:current().shuffleEnabled}});
      }
      insert(items.slice(job.index+1),1);
      insert(items.slice(0,job.index),0);
    }
    if(pending!==job)return;
    const actual=extract(current());
    if(actual.length!==job.list.length || actual.some((t,i)=>t.id!==job.list[i].id) || !actual[job.index]?.selected)throw Error('order');
    pending=null;
    clearTimeout(job.handle);
    protectedItems=null;
    queueSave(current());pointRestore();refresh();
    notice(t('loaded'));
  }catch{
    if(pending===job)failJob(job);
  }
}
function sameOrder(a,b){
  return a?.length===b?.length && a.every((v,i)=>renderer(v)?.videoId===renderer(b[i])?.videoId);
}
function failJob(job){
  clearTimeout(job.handle);
  pending=null;
  protectedItems=current()?.items;
  lastSelected=null;
  notice(t('restoreFail'));refresh();
}
function resume(index){
  if(!active || !startup[index] || pending){notice(t('unavailable'));return;}
  const job={id:startup[index].id,list:startup,index,loading:false};
  pending=job;
  job.handle=setTimeout(()=>{if(pending===job)failJob(job);},25000);
  document.dispatchEvent(new CustomEvent('yt-navigate',{detail:{endpoint:{watchEndpoint:{videoId:job.id}}}}));
  sync();
}
function sync(){
  const q=current();
  if(!q?.items?.length || (previous===q && !pending))return;
  if(ready && (previous?.items!==q.items || previous?.selectedItemIndex!==q.selectedItemIndex))
    queueMicrotask(syncTrack);
  if(prefs.repeat && modes.includes(q.repeatMode)){
    if(!restored){
      restored=true;
      const mode=read('repeat',null);
      if(modes.includes(mode) && mode!==q.repeatMode){
        store.dispatch({type:'SET_REPEAT',payload:mode});return;
      }
    }
    if(previous?.repeatMode!==q.repeatMode)write('repeat',q.repeatMode);
  }
  if(prefs.shuffle && typeof q.shuffleEnabled==='boolean'){
    if(!shuffleRestored){
      const wanted=read('shuffle',null);
      shuffleRestored=true;
      if(wanted===null)write('shuffle',q.shuffleEnabled);
      if(typeof wanted==='boolean' && wanted!==q.shuffleEnabled){
        if(pending){
          command('shuffle');
          if(current()!==q)return;
        }else queueMicrotask(()=>{if(current()?.items===q.items)command('shuffle');});
      }
    }else if(!pending && previous?.shuffleEnabled!==q.shuffleEnabled)write('shuffle',q.shuffleEnabled);
  }
  if(pending && !pending.loading && q.items.some(i=>renderer(i)?.selected && renderer(i)?.videoId===pending.id)){
    pending.loading=true;pending.items=q.items;
    const job=pending;
    queueMicrotask(()=>{if(pending===job)restoreRows(job)});
  }
  if(previous?.items!==q.items || previous?.repeatMode!==q.repeatMode || previous?.shuffleEnabled!==q.shuffleEnabled){
    queueSave(q);
    previous=q;
    if(ready)refresh();
  }
}
// Capture the two providers used by the desktop player, then immediately remove the temporary observer.
const original=Map.prototype.set;
let gotState=false,gotController=false;
function release(){if(Map.prototype.set===observe) Map.prototype.set=original}
function observe(token,provider){
  if(typeof token==='object'||typeof token==='function'){
    try{
      if(!gotState && token?.name==='STATE_STORE_TOKEN' && typeof provider?.useFactory==='function'){
        const factory=provider.useFactory;
        provider.useFactory=function(...args){
          const result=Reflect.apply(factory,this,args);
          queueMicrotask(()=>{
            store=result?.store;
            if(store?.subscribe && store?.getState){
              const update=()=>{try{sync();}catch{active=false;}};
              active=true;store.subscribe(update);update();refresh();
            }
          });
          return result;
        };
        gotState=true;
      }
      if(!gotController && token?.name==='PLAYER_CONTROLLER_TOKEN' && typeof provider?.useClass==='function'){
        provider.useClass=new Proxy(provider.useClass,{construct(target,args,ctor){
          controller=Reflect.construct(target,args,ctor);return controller;
        }});
        gotController=true;
      }
      if(gotState&&gotController)release();
    }catch{}
  }
  return Reflect.apply(original,this,[token,provider]);
}
Map.prototype.set=observe;
setTimeout(release,30000);
