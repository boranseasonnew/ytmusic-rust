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
    if(label && Number.isFinite(stamp))rows.push([stamp,label,[]]);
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
