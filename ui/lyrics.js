// A row is [start seconds, plain text, optional timed spans]. Local files stay in memory.
function parseLrc(text){
  const rows=[];
  const offset=Number(text.match(/\[offset:\s*([+-]?\d+)\]/i)?.[1]||0)/1000;
  const seconds=(match)=>Math.max(0,Number(match[1])*60+Number(match[2])+offset);
  for(const line of text.split(/\r?\n/)){
    const body=line.replace(/\[\d+:\d{1,2}(?:\.\d+)?\]/g,'').trim().replace(/^v[12]:\s*/i,'');
    const plain=body.replace(/<\d+:\d{1,2}(?:\.\d+)?>/g,'').trim();
    const timed=[...body.matchAll(/<(\d+):(\d{1,2}(?:\.\d+)?)>([^<]*)/g)]
      .map(m=>[seconds(m),m[3]]);
    const prefix=body.split(/<\d+:\d{1,2}(?:\.\d+)?>/)[0];
    let first;

    for(const match of line.matchAll(/\[(\d+):(\d{1,2}(?:\.\d+)?)\]/g)){
      const start=seconds(match);
      first??=start;
      const words=timed.map(([at,part])=>[at+start-first,part]);
      if(words.length&&prefix)words.unshift([start,prefix]);
      if(Number.isFinite(start))rows.push([start,plain,words]);
      if(rows.length>5000)throw Error('Too many lyric lines');
    }
  }
  return rows.sort((a,b)=>a[0]-b[0]);
}
function rowEnd(rows,index,duration){
  const [start,,words,until]=rows[index];
  if(Number.isFinite(until))return until;
  const last=words?.at(-1);
  if(last && last[0]>start && !last[1].trim())return last[0];
  let lo=index+1,hi=rows.length;
  while(lo<hi){const mid=(lo+hi)>>1;if(rows[mid][0]<=start)lo=mid+1;else hi=mid;}
  const end=rows[lo]?.[0]??duration;
  return last&&last[0]>=end?last[0]+.6:end;
}
// Use explicit word or syllable cues first. Plain line cues can only approximate speech.
function lyricPieces(parent,row,next){
  const [start,text,timed]=row;
  let tokens=timed;
  if(!text)return [];
  if(!timed?.length){
    const chunks=text.match(/[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}]\s*|[^\s\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}]+\s*|\s+/gu)||[];
    const weights=chunks.map(s=>Math.sqrt(Math.max(1,[...s.trim()].length))+.4);
    const total=weights.reduce((a,b)=>a+b,0);
    const duration=next-start<=Math.max(5,total*.65)?next-start:Math.min(12,total*.42);
    let elapsed=0;
    tokens=chunks.map((part,k)=>{
      const at=start+duration*elapsed/total;
      elapsed+=weights[k];
      return [at,part];
    });
    tokens.push([start+duration,'']);
  }
  const pieces=[];
  tokens.forEach(([at,part],k)=>{
    if(!part)return;
    const end=tokens[k+1]?.[0]??Math.min(next,at+2.5);
    pieces.push([at,element(parent,'span',part),end]);
  });
  return pieces;
}
// Only the visible current line is painted between media events.
function fillLyrics(pieces,time){
  for(const [start,span,end] of pieces){
    const fraction=clamp((time-start)/Math.max(.01,end-start),0,1);
    if(span.lastFraction===fraction && (fraction===1||fraction===0))continue;
    span.lastFraction=fraction;
    if(prefs.motion&&!prefs.lite)span.style.setProperty('--rise',(-.065*Math.sin(Math.PI*fraction)).toFixed(3)+'em');
    span.style.setProperty('--fill',(100*fraction).toFixed(2)+'%');
    span.classList.toggle('singing',fraction>0&&fraction<1&&!prefs.lite&&prefs.motion);
  }
}
function activeRow(rows,time){
  let lo=0,hi=rows.length;
  while(lo<hi){
    const mid=(lo+hi)>>1;
    if(rows[mid][0]<=time)lo=mid+1;
    else hi=mid;
  }
  return lo-1;
}
function normalizeName(s){return String(s||'').normalize('NFKC').toLowerCase().replace(/[^\p{L}\p{N}]/gu,'');}
function lyricsMatch(results,title,artist,duration){
  if(!Array.isArray(results))return null;
  const name=normalizeName(title),by=normalizeName(artist);
  const hits=results.filter(hit=>typeof hit?.syncedLyrics==='string' && hit.syncedLyrics.length<500000 &&
    normalizeName(hit.trackName)===name && normalizeName(hit.artistName)===by &&
    (!duration || Math.abs(Number(hit.duration)-duration)<6));
  hits.sort((a,b)=>Math.abs(a.duration-duration)-Math.abs(b.duration-duration));
  return hits[0]?.syncedLyrics;
}
let lrc=[],lrcId,lyricsSource='',lyricsRequest,localTrack='',lyricsRefresh=()=>{};
const lyricsCache=new Map();
function useLocalLyrics(rows,format){
  lyricsRequest?.abort();
  lrc=rows;lrcId=loadedId;localTrack=loadedId;lyricsSource=format;
  lyricsRefresh();
}
async function trackLyrics(id){
  if(id && localTrack===id && lrcId===id && lrc.length)return;
  lyricsRequest?.abort();lyricsRequest=null;
  lrc=[];lrcId=id;lyricsSource='';localTrack='';
  lyricsRefresh();
  if(!validId(id)||!prefs.onlineLyrics||!prefs.lyrics)return;
  const v=selection();
  if(v?.videoId!==id)return;
  const title=v?.title?.runs?.[0]?.text?.trim();
  const artist=v?.shortBylineText?.runs?.[0]?.text?.trim();
  if(!title || !artist || title.length>240 || artist.length>160)return;
  const duration=Number.isFinite(media()?.duration)?media().duration:0;
  if(lyricsCache.has(id)){
    lrc=lyricsCache.get(id);lyricsSource='LRCLIB';lyricsRefresh();return;
  }
  const task=new AbortController();lyricsRequest=task;
  const timer=setTimeout(()=>task.abort(),10000);
  lyricsSource=t('loading');lyricsRefresh();
  try{
    const params=new URLSearchParams({artist_name:artist,track_name:title});
    const res=await fetch('https://lrclib.net/api/search?'+params,{credentials:'omit',referrerPolicy:'no-referrer',signal:task.signal});
    if(!res.ok)throw Error();
    const content=lyricsMatch(await res.json(),title,artist,duration);
    if(!content)throw Error();
    const parsed=parseLrc(content);
    if(!parsed.length)throw Error();
    if(task.signal.aborted || loadedId!==id)return;
    lyricsCache.set(id,parsed);
    if(lyricsCache.size>12)lyricsCache.delete(lyricsCache.keys().next().value);
    lrc=parsed;lyricsSource='LRCLIB';
  }catch{
    if(lyricsRequest===task && localTrack!==id && !lrc.length)lyricsSource=t('unavailable');
  }finally{clearTimeout(timer);lyricsRefresh();}
}
// Plain lyrics contain no vocal timestamps. Keep the approximation local and
// invalidate it when the site reuses its side panel for a different track.
function approximateLines(text,duration){
  if(!Number.isFinite(duration)||duration<=0||!text||text.length>60000)return [];
  const lines=text.split(/\r?\n/).map(s=>s.trim()).filter(Boolean);
  if(lines.length<2||lines.length>600)return [];
  const weights=lines.map(line=>Math.sqrt(Math.min(100,[...line].length)+8));
  const unit=duration/weights.reduce((a,b)=>a+b,0);
  let elapsed=0;
  return lines.map((line,i)=>{
    const at=elapsed;
    elapsed+=weights[i]*unit;
    return [at,line,[]];
  });
}
function buildLyricsDisplay(words){
  let nativeNode,nativeText='',nativeId='',nativeDuration=0,nativeWatch;
  function nativeFallback(m){
    const side=document.querySelector('ytmusic-player-page #side-panel');
    const tab=side?.querySelectorAll('tp-yt-paper-tab')[1];
    if(!tab || !(tab.getAttribute('aria-selected')==='true'||tab.classList.contains('iron-selected')))return false;
    const shelf=side.querySelector('ytmusic-tab-renderer ytmusic-description-shelf-renderer');
    const node=shelf?.querySelector('yt-formatted-string.description, #description, .description');
    if(!node)return false;
    if(node===nativeNode && nativeId===loadedId && nativeDuration===m.duration && lrc.length)return true;
    const text=[...node.childNodes].map(n=>n.nodeName==='BR'?'\n':n.textContent).join('').trim();
    if(nativeId!==loadedId && nativeNode===node && nativeText===text)return false;
    const rows=approximateLines(text,m.duration);
    if(!rows.length)return false;
    nativeWatch?.disconnect();
    nativeId=loadedId;nativeText=text;nativeNode=node;nativeDuration=m.duration;
    nativeWatch=new MutationObserver(()=>{
      if(lyricsSource!=='YouTube Music · ≈')return;
      lrc=[];lyricsRefresh();
    });
    nativeWatch.observe(node,{subtree:true,childList:true,characterData:true});
    lrc=rows;lrcId=loadedId;lyricsSource='YouTube Music · ≈';
    return true;
  }
  document.addEventListener('click',e=>{
    if(!prefs.lyrics || !e.target.closest?.('#side-panel tp-yt-paper-tab'))return;
    for(const ms of [80,500,1600])setTimeout(lyricsRefresh,ms);
  },true);
  const panel=lyricsPanel();
  let shown,painted=-2,wordsTimed=[];
  const before=element(words,'div','',{class:'neighbor'});
  const now=element(words,'div','',{class:'sung'});
  const after=element(words,'div','',{class:'neighbor'});
  const progress=element(words,'div','',{class:'timeline'});
  let frame=0;
  function animate(pieces,m,index){
    if(!pieces.length)return;
    const tick=()=>{
      frame=0;
      if(!pieces[0][1].isConnected||document.hidden||m.paused||m.ended||prefs.lite||!prefs.motion)return;
      const time=m.currentTime+lyricOffset()/1000;
      if(activeRow(lrc,time)!==index){draw();return;}
      fillLyrics(pieces,time);
      if(pieces.some(piece=>time<piece[2]))frame=requestAnimationFrame(tick);
    };
    if(!m.paused&&!prefs.lite&&prefs.motion)frame=requestAnimationFrame(tick);
  }
  function draw(){
    if(frame){cancelAnimationFrame(frame);frame=0;}
    const m=media();
    if(prefs.lyrics && prefs.estimate && m && validId(loadedId) && !adActive() &&
      (!lrc.length || lyricsSource==='YouTube Music · ≈')){
      if(!nativeFallback(m) && lyricsSource==='YouTube Music · ≈'){lrc=[];lyricsSource='';}
    }
    if(!prefs.estimate && lyricsSource==='YouTube Music · ≈'){lrc=[];lyricsSource='';nativeWatch?.disconnect();}
    if(!prefs.lyrics || !m || !lrc.length || lrcId!==loadedId || adActive()){
      words.hidden=true;panel.reset();return;
    }
    alignSource(m);
    const time=m.currentTime+lyricOffset()/1000;
    const i=activeRow(lrc,time);
    const panelPieces=panel.update(i,time,m);
    if(panelPieces || !prefs.floatingLyrics){
      words.hidden=true;
      if(panelPieces)animate(panelPieces,m,i);
      return;
    }
    if(i<0){words.hidden=true;return;}
    const [start,text,timed]=lrc[i];
    words.hidden=!text;
    before.hidden=after.hidden=!prefs.nearby;
    if(shown!==lrc || painted!==i){
      shown=lrc;painted=i;
      before.textContent=lrc[i-1]?.[1]||'';
      after.textContent=lrc[i+1]?.[1]||'';
      now.replaceChildren();wordsTimed=[];
      if(prefs.karaoke && text){
        wordsTimed=lyricPieces(now,lrc[i],lrc[i+1]?.[0]??m.duration);
      }else now.textContent=text;
    }
    const end=lrc[i+1]?.[0]??Math.min(start+7,m.duration||Infinity);
    const ratio=clamp((time-start)/Math.max(.001,end-start),0,1);
    progress.style.transform='scaleX('+ratio+')';
    progress.hidden=!prefs.karaoke;
    fillLyrics(wordsTimed,time);animate(wordsTimed,m,i);
  }
  return force=>{if(force)painted=-2;draw();};
}
