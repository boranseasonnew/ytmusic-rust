// Player volume only. Never adjust the operating system's volume or mute state.
let paintVolume=()=>{},lastAudible=50;
function volumeLevel(m=media()){
  return !m || m.muted ? 0 : clamp(Math.round(m.volume*100),0,100);
}
function setLevel(value,anchor,wheel=false){
  const m=media();
  if(!m || adActive() || !Number.isFinite(value))return;
  const api=controller?.playerApi;
  const v=clamp(Math.round(value),0,100);
  if(volumeLevel(m)>0)lastAudible=volumeLevel(m);
  try{
    if(v && m.muted)api?.unMute?.();
    api?.setVolume?.(v);
  }catch{}
  if(m.muted && v)m.muted=false;
  if(Math.abs(m.volume-v/100)>.001)m.volume=v/100;
  if(v>0)lastAudible=v;
  paintVolume(true,anchor,wheel);
}
function volumeBy(amount,anchor){
  setLevel(volumeLevel()+amount,anchor,Boolean(anchor));
}
function toggleMute(anchor){
  const m=media();
  if(!m || adActive())return;
  const now=volumeLevel(m);
  if(now){
    lastAudible=now;
    try{controller?.playerApi?.mute?.()}catch{}
    m.muted=true;
    paintVolume(true,anchor);
  }else setLevel(Math.round(m.volume*100)||lastAudible,anchor);
}
function installVolume(root,dialog,surfaces){
  const meter=element(root,'div','',{id:'volumeMeter',role:'status',hidden:''});
  const glyph=element(meter,'div','');
  const rail=element(meter,'div','',{class:'volumeRail'});
  const fill=element(rail,'div','');
  const value=element(meter,'b','');
  const shortcuts=surfaces.map(surface=>{
    const b=button(surface.querySelector('.between')||surface,t('mute'),()=>toggleMute(surface),'speaker',true);
    b.className='volumeButton';
    return b;
  });
  let timer,lastGlyph;
  paintVolume=(show,anchor,wheel=false)=>{
    const n=volumeLevel();
    const name=n===0?'silent':n<50?'low':'speaker';
    if(name!==lastGlyph){
      for(const el of [glyph,...shortcuts]){el.replaceChildren();icon(el,name);}
      lastGlyph=name;
    }
    for(const b of shortcuts){
      b.setAttribute('aria-pressed',String(n===0));
      b.title=t('mute')+' · '+n+'%';
    }
    const slider=root.querySelector('#levelControl');
    if(slider){
      slider.value=String(n);
      root.querySelector('#levelLabel').textContent=n+'%';
      root.querySelector('#muteControl').setAttribute('aria-pressed',String(n===0));
    }
    if(!prefs.volumeHud || dialog.open){meter.hidden=true;return;}
    if(!show && meter.hidden)return;
    value.textContent=n+'%';
    fill.style.transform='scaleX('+n/100+')';
    if(!show)return;
    meter.classList.toggle("wheel",wheel);
    const rect=anchor?.getBoundingClientRect?.();
    const overCover=rect && rect.width>=230 && rect.height>185;
    const x=overCover?rect.left+rect.width/2:innerWidth/2;
    const y=overCover?rect.top+rect.height*.78:innerHeight<=280?innerHeight/2:innerHeight-155;
    meter.style.left=clamp(x,115,innerWidth-115)+'px';
    meter.style.top=clamp(y,32,innerHeight-32)+'px';
    meter.hidden=false;clearTimeout(timer);
    timer=setTimeout(()=>{meter.hidden=true},1050);
  };
  function target(e,surface){
    if(dialog.open || e.ctrlKey || e.metaKey || e.altKey || adActive() || !media())return;
    if(surface)return surface;
    const node=e.target;
    if(node.closest?.('input,textarea,select,[role=menu],[role=listbox],ytmusic-player-queue,ytmusic-popup-container'))return;
    return node.closest?.('ytmusic-player,#movie_player,ytmusic-player-bar');
  }
  function bind(container,surface){
    let remainder=0,previous=0;
    container.addEventListener('wheel',e=>{
      const dy=e.deltaY || (e.shiftKey?e.deltaX:0);
      if(!dy || (!e.shiftKey && Math.abs(e.deltaX)>Math.abs(dy)))return;
      const area=target(e,surface);
      if(!area)return;
      const art=e.target.closest?.('.volumeButton,.art,.image,#thumbnail,#song-image,img');
      const bar=surface || area.matches('ytmusic-player-bar');
      if(!(bar?(prefs.wheel || (prefs.coverWheel && art)):prefs.coverWheel))return;
      e.preventDefault();e.stopImmediatePropagation();
      // Preserve discrete wheel notches while aggregating pixel-sized trackpad events.
      if(e.timeStamp-previous>180 || Math.sign(remainder)!==Math.sign(dy))remainder=0;
      previous=e.timeStamp;
      remainder+=dy;
      if(!e.deltaMode && Math.abs(remainder)<12)return;
      remainder=0;
      volumeBy(Math.sign(dy)*(prefs.reverseWheel?1:-1)*(e.shiftKey?1:prefs.step),area);
    },{capture:true,passive:false});
    for(const kind of ['mousedown','auxclick'])container.addEventListener(kind,e=>{
      if(!prefs.middleMute || e.button!==1)return;
      const area=target(e,surface);
      if(!area || e.target.closest?.('a,button,input'))return;
      e.preventDefault();e.stopImmediatePropagation();
      if(kind==='mousedown')toggleMute(area);
    },true);
  }
  bind(document);
  for(const surface of surfaces)bind(surface,surface);
  paintVolume(false);
  document.addEventListener('loadedmetadata',e=>{if(e.target===media()&&!adActive())paintVolume(false)},true);
  document.addEventListener('volumechange',e=>{if(e.target===media()&&!adActive())paintVolume(false)},true);
}
