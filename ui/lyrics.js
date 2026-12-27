// A row is [start seconds, plain text, optional timed spans]. Local files stay in memory.
function parseLrc(text){
  const rows=[];
  const offset=Number(text.match(/\[offset:\s*([+-]?\d+)\]/i)?.[1]||0)/1000;
  const seconds=(match)=>Math.max(0,Number(match[1])*60+Number(match[2])+offset);
  for(const line of text.split(/\r?\n/)){
    const body=line.replace(/\[\d+:\d{1,2}(?:\.\d+)?\]/g,'').trim();
    const plain=body.replace(/<\d+:\d{1,2}(?:\.\d+)?>/g,'').trim();
    const timed=[...body.matchAll(/<(\d+):(\d{1,2}(?:\.\d+)?)>([^<]*)/g)]
      .map(m=>[seconds(m),m[3]]).filter(x=>x[1]);
    for(const match of line.matchAll(/\[(\d+):(\d{1,2}(?:\.\d+)?)\]/g)){
      rows.push([seconds(match),plain,timed]);
    }
  }
  return rows.sort((a,b)=>a[0]-b[0]);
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
    if(lyricsRequest===task && localTrack!==id)lyricsSource=t('unavailable');
  }finally{clearTimeout(timer);lyricsRefresh();}
}
function buildLyricsDisplay(words){
  const panel=lyricsPanel();
  let shown,painted=-2,wordsTimed=[];
  const before=element(words,'div','',{class:'neighbor'});
  const now=element(words,'div','',{class:'sung'});
  const after=element(words,'div','',{class:'neighbor'});
  const progress=element(words,'div','',{class:'timeline'});
  function draw(){
    const m=media();
    if(!prefs.lyrics || !m || !lrc.length || lrcId!==loadedId || adActive()){
      words.hidden=true;panel.reset();return;
    }
    const time=m.currentTime+prefs.offset/1000;
    const i=activeRow(lrc,time);
    if(panel.update(i,time,m) || !prefs.floatingLyrics){words.hidden=true;return;}
    if(i<0){words.hidden=true;return;}
    const [start,text,timed]=lrc[i];
    words.hidden=!text;
    before.hidden=after.hidden=!prefs.nearby;
    if(shown!==lrc || painted!==i){
      shown=lrc;painted=i;
      before.textContent=lrc[i-1]?.[1]||'';
      after.textContent=lrc[i+1]?.[1]||'';
      now.replaceChildren();wordsTimed=[];
      if(timed?.length && prefs.karaoke){
        for(const [stamp,piece] of timed)wordsTimed.push([stamp,element(now,'span',piece)]);
      }else now.textContent=text;
    }
    const end=lrc[i+1]?.[0]??Math.min(start+7,m.duration||Infinity);
    const ratio=clamp((time-start)/Math.max(.001,end-start),0,1);
    progress.style.transform='scaleX('+ratio+')';
    progress.hidden=!prefs.karaoke;
    for(let j=0;j<wordsTimed.length;j++){
      const [stamp,span]=wordsTimed[j];
      const until=wordsTimed[j+1]?.[0]??end;
      const fill=clamp((time-stamp)/Math.max(.001,until-stamp),0,1);
      span.style.setProperty('--fill',(100*fill).toFixed(1)+'%');
    }
  }
  return force=>{if(force)painted=-2;draw();};
}
