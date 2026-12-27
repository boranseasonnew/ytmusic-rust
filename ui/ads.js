// Limit response edits to the music player's own JSON. Do not modify JSON.parse,
// authorization, unrelated endpoints, media bytes or player error states.
let adObjects=0;
function isPlayerRequest(input){
  try{
    const u=new URL(input,location.origin);
    return u.origin===location.origin && /^\/youtubei\/v1\/(player|next|music\/get_queue)\/?$/.test(u.pathname);
  }catch{return false;}
}
function stripAdMetadata(data){
  if(!prefs.filter || !data || typeof data!=='object')return false;
  let removed=0;
  const seen=new Set();
  function visit(obj,depth){
    if(depth>5 || !obj || typeof obj!=='object'||seen.has(obj))return;
    seen.add(obj);
    if(Array.isArray(obj)){for(const item of obj)visit(item,depth+1);return;}
    for(const key of ['adPlacements','adSlots','playerAds','adBreakHeartbeatParams','adBreakParams']){
      if(Object.hasOwn(obj,key) && Reflect.deleteProperty(obj,key))removed++;
    }
    for(const key of ['playerResponse','ytInitialPlayerResponse','playerResponses','response','contents','playerData','queueDatas','content'])visit(obj[key],depth+1);
  }
  visit(data,0);
  adObjects+=removed;
  return removed>0;
}
function cleanText(raw){
  if(typeof raw!=='string' || !/(?:adPlacements|adSlots|playerAds|adBreakHeartbeatParams|adBreakParams)/.test(raw))return raw;
  const prefix=raw.match(/^\)\]\}'\s*/)?.[0]||'';
  try{
    const json=JSON.parse(raw.slice(prefix.length));
    return stripAdMetadata(json)?prefix+JSON.stringify(json):raw;
  }catch{return raw;}
}
function playerResponse(res){
  if(!prefs.filter || !res.ok || res.bodyUsed || !isPlayerRequest(res.url))return res;
  try{
    const json=res.json.bind(res),text=res.text.bind(res),clone=res.clone.bind(res);
    Object.defineProperties(res,{
      json:{configurable:true,value:async()=>{const data=await json();stripAdMetadata(data);return data;}},
      text:{configurable:true,value:async()=>cleanText(await text())},
      clone:{configurable:true,value:()=>playerResponse(clone())}
    });
  }catch{}
  return res;
}
function observeXHR(xhr,player){
  try{
    if(xhr.__ytmrObserved){
      delete xhr.response;delete xhr.responseText;delete xhr.__ytmrObserved;
    }
    if(!player)return;
    let lastRaw,lastClean;
    for(const key of ['response','responseText']){
      const getter=Object.getOwnPropertyDescriptor(XMLHttpRequest.prototype,key)?.get;
      if(!getter)continue;
      Object.defineProperty(xhr,key,{configurable:true,get(){
        const raw=getter.call(this);
        if(!prefs.filter || this.readyState!==4 || !isPlayerRequest(this.responseURL))return raw;
        if(raw===lastRaw)return lastClean;
        lastRaw=raw;
        if(typeof raw==='string')lastClean=cleanText(raw);
        else{if(this.responseType==='json')stripAdMetadata(raw);lastClean=raw;}
        return lastClean;
      }});
    }
    Object.defineProperty(xhr,'__ytmrObserved',{value:true,configurable:true});
  }catch{}
}
// Some watch pages expose their first response inline before the first fetch.
if(prefs.filter && !('ytInitialPlayerResponse' in window)){
  Object.defineProperty(window,'ytInitialPlayerResponse',{configurable:true,set(data){
    try{stripAdMetadata(data);}catch{}
    Object.defineProperty(window,'ytInitialPlayerResponse',{configurable:true,enumerable:true,writable:true,value:data});
  }});
}
const hideAdSurface=`
  ytmusic-player-ads-renderer,ytmusic-display-ad-renderer,ytmusic-companion-ad-renderer,
  ytmusic-ad-slot-renderer,ytmusic-promoted-video-renderer,ytmusic-player-bar .ad-info,
  .ytp-ad-overlay-container,.ytp-ad-image-overlay,.ytp-ad-player-overlay-layout,
  .ytp-ad-action-interstitial,.ytp-ad-text-overlay,.ytp-ad-survey,
  #movie_player.ad-showing video,#movie_player.ad-interrupting video,
  #movie_player.ad-showing .video-ads,#movie_player.ad-interrupting .video-ads{
    opacity:0!important;pointer-events:none!important}
  ytmusic-ad-slot-renderer,ytmusic-display-ad-renderer,ytmusic-promoted-video-renderer,
  ytmusic-companion-ad-renderer{display:none!important}`;
let earlyAds;
function watchAdState(){
  const player=document.getElementById('movie_player');
  if(!player || player===watchAdState.player)return;
  watchAdState.observer?.disconnect();
  watchAdState.player=player;
  const update=()=>{
    const m=media();
    if(m)handleAdAudio(m,adActive());
    refresh('progress');
  };
  watchAdState.observer=new MutationObserver(update);
  watchAdState.observer.observe(player,{attributes:true,attributeFilter:['class']});
  update();
}
if(document.createElement && prefs.ads){
  const early=()=>{
    if(!document.documentElement)return;
    earlyAds=document.createElement('style');
    earlyAds.textContent=hideAdSurface;
    document.documentElement.append(earlyAds);
    observer?.disconnect();
  };
  let observer;
  if(document.documentElement)early();
  else{observer=new MutationObserver(early);observer.observe(document,{childList:true});}
}
if(typeof document.addEventListener==='function'){
  document.addEventListener('DOMContentLoaded',()=>{
    try{stripAdMetadata(window.ytInitialPlayerResponse);}catch{}
  },{once:true});
}
let quietAd=null;
function restoreAdVolume(){
  if(!quietAd)return;
  const {element,muted}=quietAd;
  quietAd=null;
  if(element.muted)element.muted=muted;
}
function handleAdAudio(m,ad){
  if(!ad || !prefs.quietAds){restoreAdVolume();return;}
  if(quietAd?.element!==m){
    restoreAdVolume();
    quietAd={element:m,muted:m.muted};
  }
  if(!m.muted)m.muted=true;
}
