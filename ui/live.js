// The tray owns the Rust window. No background timer runs when it is closed.
function installLive(){
  let active=false, timer, lastRows, lastId, revision=0;
  function control(raw,m,id){
    const [target,op,value]=raw.split(' ');
    if(!id||target!==id||id!==loadedId||m!==media()||adActive())return;
    const seconds=Number(value);
    if(!Number.isFinite(seconds))return;
    if(['play','next','previous','clear'].includes(op))command(op);
    else if(op==='seek')m.currentTime=clamp(seconds,0,m.duration);
    else if(op==='a'){loopRemaining=loopLimit;loopA=seconds<0?null:clamp(seconds,0,m.duration);loopB=null;}
    else if(op==='b')loopB=loopA!==null&&seconds>loopA?Math.min(seconds,m.duration):null;
  }
  async function send(){
    clearTimeout(timer);
    if(active)return;
    active=true;
    const version=revision;
    let again=false,delay=300;
    try{
      const m=media(),track=selection();
      const id=m&&validId(loadedId)&&!adActive()&&Number.isFinite(m.duration)&&m.duration>0?loadedId:'';
      const rows=id&&prefs.lyrics&&lrcId===id?lrc:null;
      const playing=Boolean(id&&!m.paused&&!m.ended&&m.readyState>=2&&!m.seeking);
      const data={id,title:id?String(track?.title?.runs?.[0]?.text||bar()?.querySelector('.title')?.textContent||'YouTube Music').slice(0,300):'',
        artist:id?String(track?.shortBylineText?.runs?.[0]?.text||'').slice(0,300):'',
        time:id?Math.max(0,m.currentTime):0,duration:id?m.duration:1,rate:id?m.playbackRate:1,
        offset:id?clamp(lyricOffset()/1000,-60,60):0,playing,motion:prefs.motion&&!prefs.lite};
      if(id!==lastId||rows!==lastRows){
        data.lines=rows?rows.slice(0,4000).map(([at,text,parts],i)=>[at,text,parts||[],rowEnd(rows,i,m.duration)]):[];
        if(JSON.stringify(data.lines).length>121000)data.lines=[];
      }
      const result=await window.__TAURI_INTERNALS__.invoke('live_frame',{frame:JSON.stringify(data)});
      if(!Array.isArray(result))return;
      again=true;
      if(version===revision){lastId=id;lastRows=rows}
      for(const item of result)control(item,m,id);
      delay=playing?240:500;
    }catch{again=Boolean(lastId);delay=900}
    finally{
      active=false;
      if(again||version!==revision)timer=setTimeout(send,delay);
    }
  }
  window.addEventListener('ytmr-live',()=>{revision++;lastId=lastRows=undefined;send()});
}
