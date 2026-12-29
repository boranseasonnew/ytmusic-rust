// Only native tray actions can enable scrobbling. No credentials enter the page.
let sharingFlags=[false,false],listen,sharingChanged=()=>{};
async function readSharing(){
  try{
    const flags=await window.__TAURI_INTERNALS__?.invoke('sharing');
    if(!Array.isArray(flags) || flags.length!==2)return;
    sharingFlags=flags;listen=null;sharingChanged();
  }catch{sharingFlags=[false,false];listen=null;}
}
function countListen(m,now=performance.now()){
  if(!sharingFlags.some(Boolean))return;
  const d=m.duration,pos=m.currentTime;
  if(!validId(loadedId)||m.paused||m.seeking||m.ended||adActive()||!Number.isFinite(d)||d<=30){
    if(listen)listen.at=null;
    return;
  }
  if(listen?.id!==loadedId){
    listen={id:loadedId,at:now,pos,seconds:0,sent:false,start:now};
    return;
  }
  const dt=listen.at===null?0:(now-listen.at)/1000,delta=pos-listen.pos;
  listen.pos=pos;listen.at=now;
  if(listen.sent || dt<=0 || dt>8 || delta<=0 || delta>dt*m.playbackRate+.35)return;
  listen.seconds+=Math.min(dt,delta/m.playbackRate);
  if(listen.seconds<Math.min(d/2,240))return;
  const item=selection();
  const title=item?.title?.runs?.[0]?.text?.trim(),artist=item?.shortBylineText?.runs?.[0]?.text?.trim();
  if(!title||!artist||item.videoId!==loadedId)return;
  listen.sent=true;
  const elapsed=Math.floor((now-listen.start)/1000);
  window.__TAURI_INTERNALS__.invoke('record_listen',{title,artist,elapsed}).then(results=>{
    results.forEach((ok,i)=>{if(ok===false)notice(['ListenBrainz','Last.fm'][i]+' · '+t('error'));});
  }).catch(()=>notice('Scrobble · '+t('error')));
}

// Read-only estimates, with a bounded cache and backoff on service limits.
let votesRequest,votes=null,votesBlocked=0,votesStatus='',votesChanged=()=>{};
const votesCache=new Map();
function paintVotes(){
  const node=document.getElementById('ytmr-votes');
  const target=bar()?.querySelector('ytmusic-like-button-renderer,.middle-controls-buttons');
  if(!prefs.ryd||!votes||adActive()||!target){node?.remove();return;}
  const {likes,dislikes}=votes;
  const label=prefs.ratio && likes+dislikes>0
    ?(100*dislikes/(likes+dislikes)).toFixed(1)+'%'
    :new Intl.NumberFormat(language,{notation:'compact'}).format(dislikes);
  const badge=node||document.createElement('span');
  badge.id='ytmr-votes';
  badge.title='Return YouTube Dislike · ≈ '+dislikes+' / '+(likes+dislikes);
  badge.textContent='≈ '+label;
  badge.style.cssText='font:600 12px system-ui;color:#ddd;white-space:nowrap;margin-inline:5px';
  if(target.nextElementSibling!==badge)target.after(badge);
}
async function lookupVotes(id){
  votesRequest?.abort();votesRequest=null;votes=null;votesStatus='';paintVotes();votesChanged();
  if(!prefs.ryd||!validId(id))return;
  if(votesCache.has(id)){votes=votesCache.get(id);paintVotes();votesChanged();return;}
  if(Date.now()<votesBlocked){votesStatus=t('unavailable');votesChanged();return;}
  const task=new AbortController();votesRequest=task;
  const timer=setTimeout(()=>task.abort(),8000);
  votesStatus=t('loading');votesChanged();
  try{
    const r=await fetch('https://returnyoutubedislikeapi.com/votes?videoId='+id,
      {credentials:'omit',referrerPolicy:'no-referrer',signal:task.signal});
    if(r.status===429)votesBlocked=Date.now()+600000;
    if(!r.ok)throw Error();
    const {likes,dislikes,id:actual}=await r.json();
    if((actual && actual!==id)||![likes,dislikes].every(n=>Number.isSafeInteger(n)&&n>=0))throw Error();
    if(task.signal.aborted||votesRequest!==task)return;
    votes={likes,dislikes};votesCache.set(id,votes);votesStatus='';
    if(votesCache.size>50)votesCache.delete(votesCache.keys().next().value);
  }catch{if(votesRequest===task&&prefs.ryd)votesStatus=t('unavailable');}
  finally{clearTimeout(timer);paintVotes();votesChanged();}
}

function cueRows(text){
  const rows=[];
  const time=/^(?:(\d+):)?(\d{2}):(\d{2})[.,](\d{3})\s+-->/;
  for(const block of text.trim().split(/\r?\n\s*\r?\n/)){
    const lines=block.split(/\r?\n/);
    const at=lines.findIndex(line=>time.test(line));
    if(at<0)continue;
    const [,h,m,s,ms]=time.exec(lines[at]);
    const label=lines.slice(at+1).join('\n').replace(/<[^>]*>/g,'').trim();
    const stamp=Number(h||0)*3600+Number(m)*60+Number(s)+Number(ms)/1000;
    const finish=lines[at].split('-->')[1]?.trim().match(/^(?:(\d+):)?(\d{2}):(\d{2})[.,](\d{3})/);
    const end=finish?Number(finish[1]||0)*3600+Number(finish[2])*60+Number(finish[3])+Number(finish[4])/1000:NaN;
    if(label && Number.isFinite(stamp)&&end>stamp)rows.push([stamp,label,[],end]);
  }
  return rows.sort((a,b)=>a[0]-b[0]);
}

function downloadJson(name,data){
  const url=URL.createObjectURL(new Blob([JSON.stringify(data,null,2)],{type:'application/json'}));
  const a=document.createElement('a');a.download=name;a.href=url;a.click();
  setTimeout(()=>URL.revokeObjectURL(url),5000);
}
function parseQueueFile(text){
  const {version,tracks}=JSON.parse(text);
  if(version!==1||!Array.isArray(tracks)||!tracks.length||tracks.length>1000)throw Error();
  const index=Math.max(0,tracks.findIndex(v=>v?.selected===true));
  return tracks.map(({id,title,artist},i)=>{
    if(!validId(id)||typeof title!=='string'||typeof artist!=='string')throw Error();
    return {id,title:title.slice(0,300),artist:artist.slice(0,200),selected:i===index};
  });
}

let askDiscord=false,askedDiscord=false,discordOn=false,discordLast='',discordStatus='off',renderDiscord=()=>{};
async function discordInfo(){
  if(!window.__TAURI_INTERNALS__)return;
  try{
    const result=await window.__TAURI_INTERNALS__.invoke('discord_status');
    if(result.enabled!==discordOn)discordLast='';
    askDiscord=result.ask;discordOn=result.enabled;discordStatus=result.status;
    renderDiscord();
    sendDiscord();
  }catch{discordStatus='unavailable';renderDiscord();}
}
// Use the selected queue row, not the player bar, which may still show the last track.
function discordCover(item){
  const images=item?.thumbnail?.thumbnails;
  let best='',width=-1;
  if(Array.isArray(images))for(const img of images){
    if(typeof img?.url!=='string'||img.url.length>1024)continue;
    try{
      const u=new URL(img.url);
      if(u.protocol!=='https:'||u.username||u.password||u.port)continue;
      if(!['lh3.googleusercontent.com','yt3.ggpht.com','i.ytimg.com','i1.ytimg.com','i2.ytimg.com','i3.ytimg.com','i4.ytimg.com'].includes(u.hostname))continue;
      if(u.hostname.endsWith('.ytimg.com')&&!u.pathname.includes('/'+item.videoId+'/'))continue;
      const w=Number(img.width)||0;
      if(w<=width)continue;
      u.search='';u.hash='';
      best=u.href;width=w;
    }catch{}
  }
  return best||'https://i.ytimg.com/vi/'+item.videoId+'/hqdefault.jpg';
}
function sendDiscord(force=false){
  if(askDiscord&&!askedDiscord&&media()?.paused===false&&validId(loadedId)&&!adActive()){
    askedDiscord=true;
    window.__TAURI_INTERNALS__.invoke('show_discord',{lang:language}).catch(()=>{});
  }
  if(!discordOn)return;
  const m=media(),item=selection();
  const playing=validId(loadedId) && m && !m.paused && !m.ended && !adActive() && item?.videoId===loadedId;
  const clean=s=>prefs.discordClean?s.replace(/\s*(?:[-–] Topic|[(\[](?:official (?:music )?(?:video|audio)|lyrics?|visualizer)[)\]])\s*$/i,'').trim()||s:s;
  const title=playing?clean(item?.title?.runs?.[0]?.text||''):'';
  const artist=title?clean(item?.shortBylineText?.runs?.[0]?.text||''):'';
  const cover=title&&prefs.discordArt?discordCover(item):'';
  const stamp=JSON.stringify([title,artist,loadedId,cover]);
  if(!force && discordLast===stamp)return;
  discordLast=stamp;
  const rate=m?.playbackRate||1;
  const duration=title&&prefs.discordTime&&Number.isFinite(m.duration)?Math.floor(m.duration/rate):0;
  const position=duration?Math.floor(m.currentTime/rate):0;
  window.__TAURI_INTERNALS__.invoke('discord_activity',{title,artist,position,duration,cover}).catch(()=>{discordLast='';});
}
