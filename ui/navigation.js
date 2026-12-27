function toolbar(toggle){
  const host=document.createElement('div');
  host.id='ytmr-tools';
  host.style.cssText='display:flex;flex:none;align-items:center;margin-inline:4px';
  const root=host.attachShadow({mode:'closed'});
  element(root,'style',`
    button{display:grid;place-items:center;border:0;background:transparent;width:36px;height:36px;
      border-radius:50%;cursor:pointer;color:#c7c7ca;transition:background .15s}
    button:hover,button:focus-visible{color:#fff;background:#ffffff18}
    svg{width:20px;height:20px;stroke:currentColor;fill:none;stroke-linecap:round;stroke-linejoin:round;stroke-width:1.7}
    button.small svg{width:16px;height:16px}
    @media(max-height:280px){:host{display:none!important}}
  `);
  const b=button(root,t('patches'),e=>{e.stopPropagation();toggle();},'sliders',true);
  b.title+=' · Ctrl + Alt + P';
  function place(){
    const tray=document.querySelector('ytmusic-nav-bar #right-content');
    if(tray && host.parentNode!==tray)tray.prepend(host);
    for(const row of document.querySelectorAll('ytmusic-guide-entry-renderer,ytmusic-mini-guide-entry-renderer')){
      const data=row.data;
      const icon=data?.icon?.iconType;
      const url=data?.navigationEndpoint?.commandMetadata?.webCommandMetadata?.url||row.querySelector('a')?.getAttribute('href')||'';
      const label=row.textContent.trim();
      const action=({TAB_HOME:'hideHome',TAB_EXPLORE:'hideExplore',TAB_BOOKMARK:'hideLibrary',MUSIC_PREMIUM:'hideUpgrade',TAB_UPGRADE:'hideUpgrade'})[icon] ||
        (/^\/(?:premium|music_premium|paid_memberships)(?:[/?]|$)/.test(url)||/^(Yükselt|Upgrade|Get Music Premium)$/i.test(label)?'hideUpgrade':'');
      row.toggleAttribute('data-ytmr-off',!!(action&&prefs[action]));
    }
  }
  place();
  for(const delay of [300,1200,3500,8000])setTimeout(place,delay);
  document.addEventListener('yt-navigate-finish',place);
  document.addEventListener('yt-page-data-updated',place);
  return {button:b,place};
}
function cleanShare(url){
  if(!prefs.cleanLinks && !prefs.shareYT)return url;
  let u;
  try{u=new URL(url)}catch{return url}
  if(u.protocol!=='https:' || u.username || u.password || u.port ||
    !['music.youtube.com','www.youtube.com','youtube.com','youtu.be'].includes(u.hostname))return url;
  if(!/^\/(?:watch|playlist|shorts\/|channel\/|browse\/|@[\w.-]+|[\w-]{11})/.test(u.pathname))return url;
  if(prefs.cleanLinks)for(const k of [...u.searchParams.keys()]){
    if(/^(si|feature|pp|utm_.*|gclid|fbclid|embeds_referring_euri)$/i.test(k))u.searchParams.delete(k);
  }
  if(prefs.shareYT && u.hostname==='music.youtube.com' && ['/watch','/playlist'].includes(u.pathname))u.hostname='www.youtube.com';
  return u.href;
}
function openStartPage(){
  if(!prefs.startPage || location.pathname!=='/' || location.search || location.hash || (prefs.queue && prefs.autoresume && startup.length))return;
  try{
    if(sessionStorage.getItem('ytmr.start'))return;
    sessionStorage.setItem('ytmr.start','1');
    location.replace(prefs.startPage===1?'/explore':'/library');
  }catch{}
}
