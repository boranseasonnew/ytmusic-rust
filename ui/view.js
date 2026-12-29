const icons={
 loop:'M3 12V9a3 3 0 0 1 3-3h14m-3-3 3 3-3 3M21 12v3a3 3 0 0 1-3 3H4m3-3-3 3 3 3',
 speedometer:'M3 18a10 10 0 1 1 18 0zM12 14l5-6M6 13h1m5-7v1m6 6h-1',
 speaker:'M3 9h4l5-4v14l-5-4H3zM16 8q4 4 0 8M19 5q7 7 0 14',
 low:'M3 9h4l5-4v14l-5-4H3zM16 8q4 4 0 8',
 silent:'M3 9h4l5-4v14l-5-4H3zM16 9l6 6m0-6-6 6',
 sliders:'M5 3v8m0 4v6M12 3v2m0 4v12m7-18v12m0 4v2 M2 11h6v4H2zM9 5h6v4H9zM16 15h6v4h-6z',
 music:'M9 17V5l12-2v12M9 17a3.5 3 0 1 1-7 0a3.5 3 0 1 1 7 0M21 15a3.5 3 0 1 1-7 0a3.5 3 0 1 1 7 0',
 shield:'M12 2l9 4v5q0 7-9 11-9-4-9-11V6zM8 12l3 3 5-6',
 feed:'M3 4h18v7H3zM3 15h8v5H3zM15 15h6v5h-6z',
 play:'M6 3l14 9-14 9z',pause:'M6 4h3v16H6zM15 4h3v16h-3z',
 next:'M4 5l11 7-11 7zM19 5v14',previous:'M20 5L9 12l11 7zM5 5v14',
 list:'M3 5h18M3 11h11M3 17h8M16 14l6 4-6 4z',
 clock:'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M12 6v6l4 2',
 eye:'M2 12q10-16 20 0-10 16-20 0M15 12a3 3 0 1 1-6 0 3 3 0 1 1 6 0',
 screen:'M2 4h20v13H2zM8 21h8m-4-4v4',
 cloud:'M6 18a5 5 0 0 1 0-10 7 7 0 0 1 13 2 4 4 0 0 1-1 8M12 22V11m-4 4 4-4 4 4',
 search:'M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0m-2 5 6 6',
 close:'M5 5l14 14M19 5 5 19',lyrics:'M3 3h18v14H9l-6 5zM7 8h10M7 12h6',
 skip:'M12 2l9 4v5q0 7-9 11-9-4-9-11V6zM10 8l6 4-6 4z'
};
const navigation=[
 ['content','adsTab','shield',['ads','filter','skipAds','quietAds']],
 ['content','home','feed',['noShorts','noPodcasts','compact','focus','noRows','noGrid']],
 ['playback','player','play',['repeat','shuffle','endPause','speed','seek','dbl','hideVideo','hideRatings']],
 ['playback','session','list',['queue','position','autoresume']],
 ['playback','timer','clock',[]],
 ['playback','lyricsTab','lyrics',['lyrics','onlineLyrics','estimate','followLine','blurLines','karaoke','trackOffset','offset','lyricsSize','floatingLyrics','nearby']],
 ['integration','SponsorBlock','skip',['sponsor','nonMusic']],
 ['app','appearance','eye',['glass','dock','spin','blur','radius','opacity','width','glow','accent','dynamic','round','plain','noGradient']],
 ['app','desktop','screen',['chords','minimal','cleanLinks','shareYT']],
 ['app','backup','cloud',[]],
 ['playback','eq','music',['mono','balance','fade']],
 ['playback','volTitle','speaker',['coverWheel','wheel','volumeHud','step','reverseWheel','middleMute','volume']],
 ['app','nav','list',['sidebar','hideHome','hideExplore','hideLibrary','hideUpgrade','hideCast']],
 ['app','glassMenu','sliders',['glassMenu','menuBlur','menuOpacity','dim']],
 ['app','performanceTab','speedometer',['motion','lite']],
 ['integration','Return YouTube Dislike','eye',['ryd','ratio']],
 ['integration','Scrobbling','music',[]],
 ['integration','Discord Rich Presence','screen',['discordArt','discordTime','discordClean']]
];
function translatedCategories(){
  const units={fade:' s',offset:' ms',balance:'%',speed:'%',step:'%',seek:' s',lyricsSize:' px',blur:' px',radius:' px',opacity:'%',width:'%',accent:'°'};
  Object.assign(units,{menuBlur:' px',menuOpacity:'%',dim:'%'});
  const help={estimate:'YouTube Music · ≈',ryd:'returnyoutubedislikeapi.com · Video ID',onlineLyrics:t('lrclibInfo'),queue:t('queueInfo'),sponsor:t('sponsorInfo'),autoresume:t('autostartInfo'),lyrics:'LRC',filter:'DoubleClick · Google Ads',wheel:t('player'),lite:t('blur')+' · '+t('off')};
  return navigation.map(([group,name,image,keys])=>[t(group),t(name),image,keys.map(id=>[
    id,t(id),units[id]??help[id]??'',units[id]?(id==='speed'?5:id==='offset'?50:1):null
  ])]);
}
let categories=translatedCategories();
function element(parent,tag,text,attrs={}){
  const el=document.createElement(tag);
  if(text)el.textContent=text;
  for(const [name,value] of Object.entries(attrs))el.setAttribute(name,value);
  parent.append(el);return el;
}
function icon(parent,id){
  const svg=document.createElementNS('http://www.w3.org/2000/svg','svg');
  const path=document.createElementNS(svg.namespaceURI,'path');
  path.setAttribute('d',icons[id]);svg.setAttribute('aria-hidden','true');svg.setAttribute('viewBox','0 0 24 24');
  svg.append(path);parent.append(svg);return svg;
}
function button(parent,title,run,image,only=false){
  const b=element(parent,'button','',{'aria-label':title,title});
  if(image)icon(b,image);
  if(!only)element(b,'span',title);
  b.onclick=run;return b;
}
function start(){
  installLive();
  const host=element(document.documentElement,'div','',{lang:language});
  const root=host.attachShadow({mode:'closed'});
  element(root,'style',theme);
  const sheet=element(document.head,'style');
  const tools=toolbar(toggle),open=tools.button;
  const toast=element(root,'div','',{id:'toast',role:'status',hidden:''});
  const words=element(root,'div','',{id:'words',hidden:''});
  let toastTimer;
  const drawLyrics=buildLyricsDisplay(words);
  lyricsRefresh=()=>{
    drawLyrics(true);
    const info=root.querySelector('#lyricsSource');
    if(info)info.textContent=lyricsSource||'LRC';
  };
  const dialog=element(root,'dialog','',{'aria-label':t('patches')});
  const frame=element(dialog,'div','',{id:'frame'});
  const aside=element(frame,'aside');
  const brand=element(aside,'div','',{class:'brand'});icon(brand,'sliders');element(brand,'span',t('patches'));
  const body=element(frame,'section');
  const header=element(body,'header');
  const searchBox=element(header,'div','',{class:'search'});icon(searchBox,'search');
  const search=element(searchBox,'input','',{type:'search',placeholder:t('search'),'aria-label':t('search')});
  const chooser=element(header,'select','',{'aria-label':t('language'),title:t('language')});
  element(chooser,'option',t('auto'),{value:'auto'});
  for(const [id,dict] of Object.entries(languages))element(chooser,'option',dict.name,{value:id,lang:id});
  chooser.value=choice;
  const close=button(header,t('close'),toggle,'close',true);
  const main=element(body,'main');
  const footer=element(frame,'footer');
  const status=element(footer,'span','',{id:'status'});
  element(footer,'span','Prism   /   2.0 α3');
  const mini=element(root,'div','',{id:'mini'});
  let section=7;
  const tabs=[];
  let prevGroup;
  for(const idx of [0,1,2,11,3,4,5,10,6,15,16,17,7,13,12,14,8,9]){
    const [group,title,id]=categories[idx];
    if(prevGroup!==group)element(aside,'h2',group);
    prevGroup=group;
    tabs[idx]=button(aside,title,()=>{section=idx;search.value='';render();},id);
  }
  function labelButton(b,title){
    if(!b)return;
    b.title=title;b.setAttribute('aria-label',title);
    const span=b.querySelector('span');if(span)span.textContent=title;
  }
  chooser.onchange=()=>{
    choice=chooser.value;
    write('language',choice);
    language=pickLocale(choice==='auto'?deviceLanguage:choice);
    host.lang=language;
    categories=translatedCategories();
    chooser.options[0].textContent=t('auto');
    chooser.title=t('language');chooser.setAttribute('aria-label',t('language'));
    labelButton(open,t('patches'));open.title+=' · Ctrl + Alt + P';
    labelButton(close,t('close'));labelButton(document.getElementById('ytmr-entry'),t('patches'));
    brand.querySelector('span').textContent=t('patches');
    dialog.setAttribute('aria-label',t('patches'));
    search.value='';search.placeholder=t('search');search.setAttribute('aria-label',t('search'));
    const headings=[...new Set(categories.map(c=>c[0]))];
    aside.querySelectorAll('h2').forEach((h,i)=>h.textContent=headings[i]);
    tabs.forEach((b,i)=>labelButton(b,categories[i][1]));
    mini.querySelectorAll('button').forEach((b,i)=>labelButton(b,t(['prev','toggle','next','mini','mute','loop'][i])));
    floating.row.querySelectorAll('button').forEach((b,i)=>labelButton(b,t(['prev','toggle','next','mute','loop'][i])));
    progress.setAttribute('aria-label',t('positionLabel'));
    updateLoops();
    dockProgress.setAttribute('aria-label',t('positionLabel'));
    if(!prefs.sponsor)sponsorStatus=t('off');
    render();
  };
  function player(parent){
    const row=element(parent,'div','',{class:'between'});
    const art=element(row,'div','',{class:'art'});icon(art,'music');
    const meta=element(row,'div','',{class:'meta'});
    const title=element(meta,'b','Prism');
    const artist=element(meta,'small',t('select'));
    button(row,t('prev'),()=>command('previous'),'previous',true);
    const play=button(row,t('toggle'),()=>command('play'),'play',true);play.className='play';
    button(row,t('next'),()=>command('next'),'next',true);
    let lastArt='',lastState;
    return {row,update(){
      const selected=selection();
      const item=startup.find(v=>v.selected)||startup[0];
      title.textContent=selected?.title?.runs?.[0]?.text||bar()?.querySelector('.title')?.textContent?.trim()||item?.title||'Prism';
      artist.textContent=selected?.shortBylineText?.runs?.[0]?.text||item?.artist||t('select');
      const src=bar()?.querySelector('img.image,.image img')?.currentSrc;
      if(src!==lastArt){
        art.replaceChildren();lastArt=src;
        if(src && /^https:\/\/(?:[\w-]+\.)*(?:ggpht\.com|googleusercontent\.com|ytimg\.com)\//.test(src))element(art,'img','',{src,alt:''});
        else icon(art,'music');
      }
      const playing=media()?.paused===false;
      art.classList.toggle('spin',playing&&prefs.spin&&!prefs.lite&&prefs.motion);
      if(playing!==lastState){play.replaceChildren();icon(play,playing?'pause':'play');lastState=playing;}
    }};
  }
  const smallPlayer=player(mini);
  async function resizeWindow(){
    try{
      await window.__TAURI_INTERNALS__.invoke('toggle_mini');
    }catch{notice(t('tray')+' → '+t('mini'));}
  }
  button(smallPlayer.row,t('mini'),resizeWindow,'screen',true);
  const floating=player(root);
  floating.row.id='dock';
  floating.row.hidden=true;
  installVolume(root,dialog,[mini,floating.row]);
  const loops=[smallPlayer.row,floating.row].map(row=>{
    const b=button(row,t('loop'),()=>command('repeat'),'loop',true);
    b.className='loopButton';
    return b;
  });
  function updateLoops(){
    const index=Math.max(0,modes.indexOf(current()?.repeatMode));
    for(const b of loops){
      b.dataset.mode=modes[index];
      b.setAttribute('aria-pressed',String(index!==0));
      labelButton(b,t('loop').split('|')[index]);
    }
  }
  for(const surface of [mini,floating.row]){
    const meta=surface.querySelector('.meta');
    let gesture;
    meta.onpointerdown=e=>{
      if(!e.isPrimary || e.button!==0)return;
      meta.setPointerCapture(e.pointerId);
      gesture={id:e.pointerId,x:e.clientX,y:e.clientY};
    };
    meta.onlostpointercapture=()=>{gesture=null;};
    meta.onpointerup=e=>{
      if(gesture?.id!==e.pointerId)return;
      const dx=e.clientX-gesture.x,dy=e.clientY-gesture.y;
      gesture=null;
      if(Math.abs(dx)>42 && Math.abs(dx)>Math.abs(dy)*1.6)command(dx<0?'next':'previous');
    };
    meta.ondblclick=()=>{if(prefs.dbl)command('play');};
  }
  floating.row.querySelector('.art').onclick=()=>{change('dock',false);};
  const progress=element(mini,'input','',{type:'range',min:0,max:1000,value:0,'aria-label':t('positionLabel')});
  const dockProgress=progress.cloneNode();
  floating.row.append(dockProgress);
  const clockText=s=>Math.floor(s/60)+':'+String(Math.floor(s%60)).padStart(2,'0');
  function seekPaint(input,m){
    input.style.setProperty('--played',input.value/10+'%');
    input.setAttribute('aria-valuetext',clockText(Math.round(input.value*m.duration/1000))+' / '+clockText(m.duration));
    const ranges=m.buffered;
    let end=0;
    for(let i=0;i<(ranges?.length||0);i++){
      if(ranges.start(i)<=m.currentTime && ranges.end(i)>=m.currentTime)end=ranges.end(i);
    }
    input.style.setProperty('--buffered',Math.min(100,end*100/m.duration)+'%');
  }
  for(const input of [progress,dockProgress]){
    input.className='seekBar';
    const tip=element(input.parentNode,'output','',{class:'seekHint',hidden:''});
    input.oninput=()=>{
      const m=media();
      if(!m || !Number.isFinite(m.duration)||adActive())return;
      m.currentTime=input.value*m.duration/1000;
      seekPaint(input,m);
    };
    input.onpointermove=e=>{
      const m=media();
      if(!Number.isFinite(m?.duration)||adActive()){tip.hidden=true;return;}
      const rect=input.getBoundingClientRect();
      const x=clamp(e.clientX-rect.left,0,rect.width);
      tip.textContent=clockText(Math.round(x*m.duration/rect.width));
      tip.style.left=(input.offsetLeft+clamp(x,25,rect.width-25))+'px';
      tip.style.top=(input.offsetTop-29)+'px';
      tip.hidden=false;
    };
    input.onpointerleave=input.onpointercancel=()=>{tip.hidden=true;};
  }
  let sample,cover='',albumTint='';
  function colorize(){
    const src=bar()?.querySelector('img.image,.image img')?.currentSrc||'';
    if(cover===src)return;
    cover=src;albumTint='';
    if(!prefs.dynamic || !/^https:\/\/(?:[\w-]+\.)*(?:ggpht\.com|googleusercontent\.com|ytimg\.com)\//.test(src)){style();return;}
    const img=new Image();
    img.crossOrigin='anonymous';img.referrerPolicy='no-referrer';
    img.onload=()=>{
      if(src!==cover || !prefs.dynamic)return;
      try{
        const canvas=document.createElement('canvas');canvas.width=canvas.height=8;
        const ctx=canvas.getContext('2d');ctx.drawImage(img,0,0,8,8);
        const data=ctx.getImageData(0,0,8,8).data;
        const rgb=[0,0,0];
        let weight=0;
        for(let i=0;i<data.length;i+=4){
          const c=data.subarray(i,i+3),w=Math.max(...c)-Math.min(...c)+1;
          weight+=w;for(let j=0;j<3;j++)rgb[j]+=c[j]*w;
        }
        albumTint=rgb.map(x=>Math.round(16+.4*x/weight)).join(',');
        style();
      }catch{albumTint='';style();}
    };
    img.src=src;
  }
  document.addEventListener('load',e=>{
    if(e.target?.tagName==='IMG' && e.target.closest('ytmusic-player-bar')){colorize();refresh();}
  },true);
  notice=message=>{
    clearTimeout(toastTimer);toast.textContent=message;toast.hidden=false;
    if(dialog.open)dialog.append(toast);else root.append(toast);
    toastTimer=setTimeout(()=>{toast.hidden=true;},2800);
  };
  function style(){
    open.classList.toggle('small',prefs.minimal);
    host.toggleAttribute('quiet',prefs.lite||!prefs.motion);
    host.toggleAttribute('lite',prefs.lite);
    open.style.transition=prefs.lite||!prefs.motion?'none':'';
    const blur=prefs.lite?0:prefs.menuBlur;
    const glassColor='rgba(20,19,25,'+prefs.menuOpacity/100+')';
    dialog.style.background=prefs.glassMenu?'linear-gradient(145deg,#ffffff0b,transparent 55%),'+glassColor:'#111115';
    dialog.style.backdropFilter=prefs.glassMenu?'blur('+blur+'px) saturate(135%)':'none';
    dialog.style.setProperty('--dim',prefs.dim/100);
    const background=prefs.dynamic&&albumTint?'rgba('+albumTint+','+prefs.opacity/100+')':prefs.glow?'hsla('+prefs.accent+',35%,22%,'+prefs.opacity/100+')':'rgba(32,31,36,'+prefs.opacity/100+')';
    mini.style.background=prefs.dynamic&&albumTint?'linear-gradient(130deg,rgb('+albumTint+'),#131216)':'';
    const surface=`background:linear-gradient(120deg,#ffffff20,transparent 65%),${background}!important;
      backdrop-filter:blur(${prefs.lite?0:prefs.blur}px) saturate(140%)!important;border-radius:${prefs.radius}px!important;`;
    if(sample)sample.row.style.cssText=(prefs.glass?surface:'background:#212121;')+'width:'+prefs.width+'%';
    floating.row.style.cssText=prefs.glass?surface:'background:#1a191e;';
    words.style.fontSize=prefs.lyricsSize+'px';
    if(!prefs.lyrics)words.hidden=true;
    sheet.textContent=[
      `#side-panel[data-ytmr-position]{position:relative!important}
       #side-panel [data-ytmr-covered]{opacity:0!important}
       #ytmr-lyrics-tab{position:absolute;z-index:10;background:transparent;border:0;padding:0;
         color:#aaa;cursor:pointer;font:600 14px Roboto,system-ui,sans-serif;text-transform:uppercase}
       #ytmr-lyrics-tab:hover,#ytmr-lyrics-tab:focus-visible,#ytmr-lyrics-tab[aria-expanded=true]{color:white}
       #ytmr-lyrics-tab[aria-expanded=true]{box-shadow:inset 0 -2px white}
       #side-panel[data-ytmr-local] #selectionBar{opacity:0!important}
       #ytmr-lyrics-body{position:absolute;inset:0;z-index:9;background:var(--ytmusic-background,#030303);overflow:hidden}
       #ytmr-lyrics-body[hidden]{display:none!important}`,
      '[data-ytmr-off]{display:none!important}',
      prefs.glassMenu&&'ytmusic-menu-popup-renderer,ytmusic-multi-page-menu-renderer,ytmusic-settings-page,tp-yt-paper-dialog.ytmusic-popup-container{background:'+glassColor+'!important;backdrop-filter:blur('+blur+'px) saturate(135%)!important;border:1px solid #ffffff1f;border-radius:18px!important}',
      prefs.hideCast&&'ytmusic-nav-bar ytmusic-cast-button,ytmusic-nav-bar ytmusic-cast-button-renderer,ytmusic-nav-bar #cast-button,ytmusic-nav-bar yt-cast-button,ytmusic-nav-bar ytmusic-cast-launcher{display:none!important}',
      prefs.noRows&&'ytmusic-browse-response ytmusic-carousel-shelf-renderer{display:none!important}',
      prefs.noGrid&&'ytmusic-browse-response ytmusic-grid-renderer{display:none!important}',
      'ytmusic-tab-renderer[data-ytmr-synced]{overflow:hidden!important;scrollbar-gutter:auto!important}ytmusic-tab-renderer[data-ytmr-synced]>:not(#ytmr-synced){display:none!important}',
      prefs.ads&&hideAdSurface,
      prefs.dock&&'@media(min-height:281px){ytmusic-player-bar{visibility:hidden!important;pointer-events:none!important}}',
      prefs.glass && `ytmusic-player-bar#player-bar,ytmusic-app ytmusic-player-bar{
        position:fixed!important;bottom:13px!important;left:50%!important;transform:translateX(-50%)!important;
        width:min(${prefs.width}vw,1440px)!important;min-width:min(94vw,780px)!important;
        ${surface}border:1px solid #ffffff2e!important;box-shadow:0 8px 36px #0008,inset 0 1px #ffffff18!important;
        padding:0 13px!important;box-sizing:border-box!important}
        ytmusic-player-bar #progress-bar{width:92%!important;left:4%!important}
        ytmusic-app-layout{--ytmusic-player-bar-height:86px}
        @media(max-width:900px){ytmusic-player-bar .time-info{display:none!important}}`,
      prefs.round&&'ytmusic-player-bar .image,ytmusic-thumbnail-renderer,ytmusic-two-row-item-renderer .thumbnail{border-radius:14px!important;overflow:hidden}',
      prefs.hideRatings&&'ytmusic-player-bar ytmusic-like-button-renderer,#ytmr-votes{display:none!important}',
      prefs.noGradient&&'ytmusic-player-page,ytmusic-player-page #background,ytmusic-player-page #player-page{background:#080808!important;background-image:none!important}',
      prefs.plain&&'ytmusic-browse-response,ytmusic-app-layout,#background.ytmusic-browse-response,ytmusic-nav-bar{background:#000!important}',
      (prefs.lite||!prefs.motion)&&'ytmusic-app *,ytmusic-app *::after,ytmusic-app *::before{transition:none!important;animation-duration:0.01ms!important;animation-iteration-count:1!important}',
      prefs.motion&&!prefs.lite&&'@keyframes ytmr-arrive{from{opacity:0;translate:0 12px}to{opacity:1;translate:0 0}}ytmusic-browse-response :is(ytmusic-carousel-shelf-renderer,ytmusic-shelf-renderer):nth-child(-n+6){animation:ytmr-arrive .56s cubic-bezier(.2,.7,.15,1) backwards}ytmusic-browse-response :is(ytmusic-carousel-shelf-renderer,ytmusic-shelf-renderer):nth-child(2){animation-delay:45ms}ytmusic-browse-response :is(ytmusic-carousel-shelf-renderer,ytmusic-shelf-renderer):nth-child(3){animation-delay:90ms}ytmusic-browse-response :is(ytmusic-carousel-shelf-renderer,ytmusic-shelf-renderer):nth-child(n+4){animation-delay:135ms}@keyframes ytmr-menu-in{from{opacity:0;transform:translateY(-5px)}to{opacity:1;transform:none}}ytmusic-menu-popup-renderer,ytmusic-multi-page-menu-renderer{animation:ytmr-menu-in .18s ease-out!important}ytmusic-player-bar .image{transition:transform .2s ease!important}ytmusic-player-bar .image:hover{transform:scale(1.05)}',
      prefs.ads&&'ytmusic-mealbar-promo-renderer,ytmusic-statement-banner-renderer,ytmusic-promoted-sparkles-web-renderer,ytmusic-premium-upsell-renderer,ytmusic-banner-promo-renderer,ytmusic-guide-entry-renderer:has(a[href*="premium"]){display:none!important}',
      prefs.hideVideo&&'ytmusic-player video{visibility:hidden!important}',
      prefs.sidebar&&'#mini-guide,ytmusic-guide-renderer,ytmusic-mini-guide-renderer{display:none!important}ytmusic-app-layout{--ytmusic-guide-width:0px!important;--ytmusic-mini-guide-width:0px!important}',
      prefs.compact&&'ytmusic-two-row-item-renderer{width:136px!important;max-width:136px!important}',
      prefs.focus&&'ytmusic-chip-cloud-renderer,ytmusic-header-renderer,ytmusic-chip-cloud-chip-renderer{display:none!important}',
      prefs.noShorts&&'ytmusic-carousel-shelf-renderer:has(a[href*="/shorts/"]),ytmusic-reel-shelf-renderer{display:none!important}',
      prefs.noPodcasts&&'ytmusic-carousel-shelf-renderer:has(a[href*="/podcast/"]),ytmusic-two-row-item-renderer:has(a[href*="/podcast/"]){display:none!important}'
    ].filter(Boolean).join('\n');
    earlyAds?.remove();earlyAds=null;
  }
  refresh=(type)=>{
    const m=media();
    if(type!=='progress'){
      updateLoops();
      const offsetInput=dialog.open&&prefs.trackOffset&&main.querySelector('input[data-track]');
      if(offsetInput&&offsetInput.dataset.track!==loadedId){
        offsetInput.dataset.track=loadedId;offsetInput.value=lyricOffset();offsetInput.disabled=!validId(loadedId);
        offsetInput.closest('label').querySelector('small').textContent=lyricOffset()+' ms';
      }
      paintVotes();
      status.textContent=storageError?t('error'):active?t('connected'):t('waiting');
      status.className=active&&!storageError?'online':'';
      if(innerHeight<=280)smallPlayer.update();
      floating.row.hidden=!prefs.dock||!current()?.items?.length;
      if(!floating.row.hidden)floating.update();
      if(dialog.open)sample?.update();
    }
    const slider=innerHeight<=280?progress:!floating.row.hidden?dockProgress:null;
    if(slider && m && Number.isFinite(m.duration) && m.duration>0 && !slider.matches(':active') && !adActive()){
      const value=Math.round(m.currentTime*1000/m.duration);
      slider.value=String(value);
      seekPaint(slider,m);
    }
    drawLyrics(false);
  };
  function change(id,value){
    if(id==='offset'&&prefs.trackOffset){
      if(validId(loadedId)){
        offsets.delete(loadedId);
        if(value)offsets.set(loadedId,value);
        if(offsets.size>200)offsets.delete(offsets.keys().next().value);
        write('offsets',[...offsets]);
      }
      drawLyrics(true);return;
    }
    prefs[id]=value;
    if(id==='trackOffset'){
      if(!value){offsets.clear();write('offsets',null);}
      drawLyrics(true);
    }
    if(id.startsWith('discord'))sendDiscord(true);
    if(id==='ryd'){if(!value)votesCache.clear();lookupVotes(loadedId);}
    if(id==='ratio')paintVotes();
    if(id==='fade'&&graph)adjustFade(graph.media);
    if(id.startsWith('hide'))tools.place();
    if(id==='volumeHud')paintVolume(false);
    if(id==='quietAds'&&!value)restoreAdVolume();
    if(id==='onlineLyrics' || id==='lyrics'){
      if(id==='onlineLyrics' && value)prefs.lyrics=true;
      if(!prefs.onlineLyrics)lyricsCache.clear();
      trackLyrics(loadedId);
    }
    if(['estimate','karaoke','nearby','offset','floatingLyrics','blurLines','followLine','lyricsSize'].includes(id))drawLyrics(true);
    if(id==='dynamic'){cover='';albumTint='';colorize();}
    if(id==='balance'||id==='mono')configureAudio();
    if(id==='queue'){
      lastItems=null;pending=null;
      if(!value){startup=[];lastSelected=null;write('queue',null);write('point',null);savedPoint=null;}
      else if(active)queueSave(current());
    }
    if(id==='position'&&!value){savedPoint=null;write('point',null);}
    if(id==='repeat'){write('repeat',value?current()?.repeatMode??null:null);restored=true;}
    if(id==='shuffle')write('shuffle',value?current()?.shuffleEnabled??null:null);
    if(id==='volume')write('volume',value?media()?.volume??null:null);
    if(id==='speed' && media())media().playbackRate=value/100;
    if(id==='sponsor'||id==='nonMusic')loadSegments(loadedId);
    write('prefs',prefs);style();refresh();
  }
  function entry([id,title,info,step]){
    const row=element(main,'label');
    const text=element(row,'span',title);
    const initial=id==='offset'?lyricOffset():prefs[id];
    const hint=element(text,'small',step?initial+info:info);
    const input=element(row,'input','',{'aria-label':title,type:step?'range':'checkbox'});
    if(step){[input.min,input.max]=limits[id];input.step=step;input.value=initial;
      if(id==='offset'){input.dataset.track=loadedId;input.disabled=prefs.trackOffset&&!validId(loadedId);}}
    else input.checked=prefs[id];
    if(id==='motion'){input.dataset.motion='';input.disabled=prefs.lite;input.checked=prefs.motion&&!prefs.lite;}
    input.oninput=()=>{
      change(id,step?Number(input.value):input.checked);
      if(id==='lite'){
        const motion=main.querySelector('[data-motion]');
        if(motion){motion.disabled=prefs.lite;motion.checked=prefs.motion&&!prefs.lite;}
      }
      if(step)hint.textContent=input.value+info;
      if(id==='queue'||id==='onlineLyrics'||id==='trackOffset')render();
    };
  }
  const h2=text=>element(main,'h2',text);
  const p=text=>element(main,'p',text);
  const actions=()=>element(main,'div','',{class:'actions'});
  function fileAction(parent,title,accept,load){
    button(parent,title,()=>{
      const file=document.createElement('input');file.type='file';file.accept=accept;
      file.onchange=async()=>{
        try{
          const selected=file.files[0];if(!selected)return;
          if(selected.size>1048576)throw Error();
          load(await selected.text());
        }catch{notice(t('error'));}
      };
      file.click();
    });
  }
  function extras(){
    if(section===15){
      const stats=p('');
      votesChanged=()=>{stats.textContent=votes?'≈  👍 '+votes.likes+'     👎 '+votes.dislikes:votesStatus||t('off');};
      votesChanged();
      p('returnyoutubedislike.com');
    }
    if(section===17){
      const line=p('');
      renderDiscord=()=>{line.textContent='Discord · '+(discordStatus==='connected'?'✓':t(discordStatus));};
      renderDiscord();discordInfo();
      p(t('tray')+' → '+t('share'));
      p(t('discordConsent'));
      button(actions(),t('share')+' / '+t('off'),async()=>{
        try{await window.__TAURI_INTERNALS__.invoke('show_discord',{lang:language});}
        catch{notice(t('unavailable'));}
      },'screen');
      button(actions(),t('reload'),discordInfo);
    }
    if(section===16){
      const status=p('');
      sharingChanged=()=>{status.textContent=['ListenBrainz','Last.fm'].map((n,i)=>n+'  '+(sharingFlags[i]?'✓':t('off'))).join('   /   ');};
      sharingChanged();
      p(t('tray')+' → ListenBrainz / Last.fm · Scrobble');
      p('> 30 s   ·   50% / 240 s');
      p('ListenBrainz · YTMUSIC_LISTENBRAINZ_TOKEN');
      p('Last.fm · YTMUSIC_LASTFM_KEY · YTMUSIC_LASTFM_SECRET · YTMUSIC_LASTFM_SESSION');
    }
    if(section===3){
      const row=actions();
      button(row,t('save')+' · '+t('session'),()=>{
        const tracks=current()?.items?.length?extract(current()):startup;
        if(!tracks.length){notice(t('empty'));return;}
        const data={version:1,tracks};
        if(tracks.length>1000||new Blob([JSON.stringify(data,null,2)]).size>1048576){notice(t('error'));return;}
        downloadJson('ytmusic-queue.json',data);
      });
      fileAction(row,t('import')+' · '+t('session'),'.json',text=>{
        const list=parseQueueFile(text);
        if(pending||!active)throw Error();
        startup=list;savedPoint=null;
        render();notice(t('loaded')+' · '+list.length);
      });
    }
    if(section===14){
      p(t('lite')+' · '+t('motion')+' / '+t('blur')+' → '+t('off'));
    }
    if(section===12){
      const row=element(main,'label');
      element(row,'span',t('startPage'));
      const menu=element(row,'select','',{'aria-label':t('startPage')});
      ['home','explore','library'].forEach((key,i)=>element(menu,'option',t(key),{value:i}));
      menu.value=String(prefs.startPage);menu.onchange=()=>change('startPage',Number(menu.value));
    }
    if(section===10){
      const row=element(main,'label');
      element(row,'span',t('enable'));
      const on=element(row,'input','',{type:'checkbox','aria-label':t('enable')});
      on.checked=effects;
      on.onchange=async()=>{
        on.disabled=true;
        if(!await toggleAudio(on.checked))notice(t('soundHint'));
        on.checked=effects;on.disabled=false;
      };
      p(t('soundHint'));
      const presets=actions();
      for(const [key,profile] of Object.entries(audioProfiles))button(presets,t(key),()=>{
        levels=profile.slice();write('bands',levels);configureAudio();render();
      });
      const rack=element(main,'div','',{class:'rack'});
      bands.forEach((hz,i)=>{
        const rail=element(rack,'div');
        const text=element(rail,'small',String(levels[i]));
        const slider=element(rail,'input','',{type:'range',min:-12,max:12,value:levels[i],step:1,'aria-label':hz+' Hz'});
        element(rail,'small',hz>=1000?hz/1000+'k':String(hz));
        slider.oninput=()=>{levels[i]=Number(slider.value);text.textContent=slider.value;configureAudio();};
        slider.onchange=()=>write('bands',levels);
      });
    }
    if(section===0)p(t('filter')+' · '+(filterCount+adObjects)+'     /     '+t('skip')+' · '+skippedCount);
    if(section===2){
      h2('A–B');
      const row=actions();
      button(row,'A',()=>command('a'));button(row,'B',()=>command('b'));button(row,t('clear'),()=>command('clear'));
    }
    if(section===3 && (prefs.queue || startup.length)){
      h2(t('last')+' · '+startup.length);
      if(startup.length){
        button(actions(),t('resume'),()=>{toggle();resume(Math.max(0,startup.findIndex(t=>t.selected)));},'play').className='primary';
        startup.forEach((track,index)=>{
          const b=button(main,track.title,()=>{toggle();resume(index);});
          b.className='track'+(track.selected?' chosen':'');
          b.prepend(element(b,'b',String(index+1)));
        });
      }else p(t('empty'));
    }
    if(section===4){
      p(timerEnd?new Date(timerEnd).toLocaleTimeString(language):stopOnEnd?t('after'):t('off'));
      const row=actions();
      for(const n of [10,20,30,45,60,90])button(row,n+' min',()=>{sleepTimer(n);render();});
      button(row,t('after'),()=>{sleepTimer(-1);render();});button(row,t('cancel'),()=>{sleepTimer(0);render();});
    }
    if(section===5){
      element(main,'p',lyricsSource||'LRC',{id:'lyricsSource'});
      fileAction(actions(),t('openLrc')+' / SRT / VTT','.lrc,.srt,.vtt',text=>{
        const parsed=text.includes("-->")?cueRows(text):parseLrc(text);if(!parsed.length)throw Error();
        change('lyrics',true);useLocalLyrics(parsed,text.includes('-->')?'SRT / VTT':'LRC');render();notice(t('loaded')+' · '+parsed.length);
      });
    }
    if(section===6)p('SponsorBlock · '+sponsorStatus);
    if(section===8){
      button(actions(),t('updates'),async()=>{
        try{await window.__TAURI_INTERNALS__.invoke('show_updates',{lang:language});}
        catch{notice(t('unavailable'));}
      },'cloud').className='primary';
      button(actions(),t('copyTrack'),async()=>{
        const id=selection()?.videoId;
        if(!validId(id)){notice(t('select'));return;}
        try{await navigator.clipboard.writeText(cleanShare('https://music.youtube.com/watch?v='+id));notice(t('copyTrack')+' ✓');}
        catch{notice(t('unavailable'));}
      },'cloud');
      button(actions(),t('mini'),resizeWindow,'screen').className='primary';
      p('Ctrl + Alt + M');
      h2(t('tray'));p(t('local')+' · '+t('crossfade'));p(t('click')+' → '+t('mini'));p(t('share')+' · Discord Rich Presence');
      h2(t('chords'));p('Ctrl + Alt + P  ·  '+t('patches'));p('Shift + ← / →  ·  '+t('seek'));p('Shift + ↑ / ↓  ·  '+t('step'));p('Shift + R / S  ·  '+t('repeat')+' / '+t('shuffle'));p('Shift + A / B / X  ·  A–B / '+t('clear'));
    }
    if(section===9){
      p(t('backupInfo'));
      const row=actions();
      button(row,t('save'),()=>{
        downloadJson('Prism.json',{version:2,prefs,bands:levels});
      });
      fileAction(row,t('import'),'.json',text=>{
        const data=JSON.parse(text);if(data.version!==2||!data.prefs||typeof data.prefs!=='object')throw Error();
        const safe=settings(data.prefs);
        if(Array.isArray(data.bands)&&data.bands.length===10&&data.bands.every(v=>Number.isInteger(v)&&Math.abs(v)<=12)){levels=data.bands;write('bands',levels);configureAudio();}
        for(const key of ['ryd','sponsor','autoresume','queue','onlineLyrics'])safe[key]=prefs[key];
        for(const [k,v] of Object.entries(safe))if(v!==prefs[k])change(k,v);
        notice(t('loaded'));
      });

      const reset=button(actions(),t('reset'),()=>{
        for(const [id] of categories[7][3])change(id,defaults[id]);
        notice(t('loaded'));
      });reset.className='primary';
    }
  }
  const fold=s=>s.toLocaleLowerCase(language).normalize('NFD').replace(/[\u0300-\u036f]/g,'').replaceAll('ı','i');
  function render(){
    renderDiscord=votesChanged=sharingChanged=()=>{};
    main.replaceChildren();main.scrollTop=0;sample=null;
    const query=fold(search.value.trim());
    tabs.forEach((t,i)=>t.classList.toggle('on',!query&&i===section));
    if(query){
      let count=0;
      if(fold(t('updates')).includes(query)){
        button(main,t('updates'),()=>tabs[8].click(),'cloud');count++;
      }
      for(const [group,title,,entries] of categories){
        const hits=entries.filter(row=>fold([group,title,...row].join(' ')).includes(query));
        if(hits.length){h2(title);hits.forEach(entry);count+=hits.length;}
        else if(fold(title).includes(query)){
          button(main,title,()=>tabs[categories.findIndex(c=>c[1]===title)].click());count++;
        }
      }
      if(!count)p(t('none'));
    }else{
      const [,title,,entries]=categories[section];
      element(main,'h1',title);
      if(section===11){
        const row=element(main,'div','',{class:'between',id:'volumeCard'});
        const mute=button(row,t('mute'),()=>toggleMute(),'speaker',true);
        mute.id='muteControl';
        const slider=element(row,'input','',{type:'range',id:'levelControl',min:0,max:100,step:1,'aria-label':t('volTitle')});
        element(row,'b','',{id:'levelLabel'});
        slider.oninput=()=>setLevel(Number(slider.value));
        paintVolume(false);
        p('Shift + ↕  ·  1%       /       Shift + M  ·  '+t('mute'));
      }
      if(section===7){sample=player(element(main,'div','',{class:'preview'}));sample.row.id='sample';style();sample.update();}
      entries.forEach(entry);extras();
    }
    refresh();
  }
  function toggle(){
    if(dialog.open){dialog.close();return;}
    search.value='';dialog.showModal();render();search.focus();
  }
  search.oninput=render;
  root.addEventListener('keydown',e=>{if(e.key!=='Escape')e.stopPropagation();});
  document.addEventListener('keydown',e=>{if(e.ctrlKey&&e.altKey&&e.code==='KeyP'){e.preventDefault();toggle();}},true);
  document.addEventListener('keydown',e=>{if(e.ctrlKey&&e.altKey&&!e.repeat&&e.code==='KeyM'){e.preventDefault();resizeWindow();}},true);
  window.addEventListener('ytmr-patches',toggle);
  window.addEventListener('resize',()=>{if(innerHeight<=280&&dialog.open)dialog.close();refresh();});
  // Add an entry to the site's own settings panel when it is created.
  const installEntry=()=>{
    const list=document.querySelector('ytmusic-settings-page tp-yt-paper-listbox,ytmusic-settings-page [role=listbox],ytmusic-settings-page #settings-menu,ytmusic-settings-page #tabs');
    if(!list || document.getElementById('ytmr-entry'))return;
    const b=button(list.parentElement,t('patches'),e=>{e.stopPropagation();toggle();});
    b.id='ytmr-entry';b.style.cssText='display:flex;align-items:center;gap:10px;background:none;color:#cfbaff;border:0;cursor:pointer;font:500 15px "Segoe UI";padding:14px 16px';
    list.parentElement.style.position='relative';
    list.style.marginTop='48px';
    b.style.cssText+=';position:absolute;inset:0 auto auto 0;width:210px;height:48px;font-size:14px;font-weight:600;z-index:1;';
    list.before(b);
  };
  document.addEventListener('yt-navigate-finish',installEntry);
  let entryTimeout;
  document.addEventListener('click',()=>{
    if(dialog.open)return;
    clearTimeout(entryTimeout);
    entryTimeout=setTimeout(()=>{installEntry();if(!document.getElementById('ytmr-entry'))entryTimeout=setTimeout(installEntry,900);},250);
  },true);
  style();colorize();initPlayback();ready=true;refresh();
  openStartPage();
  if(prefs.queue && prefs.autoresume && startup.length && location.pathname==='/'){
    setTimeout(()=>{if(!current()?.items?.length && location.pathname==='/')resume(Math.max(0,startup.findIndex(t=>t.selected)));},2000);
  }
}
if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',start,{once:true});else start();
