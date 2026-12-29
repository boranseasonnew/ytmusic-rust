// Offline WebView behavior test. Every request is intercepted and fulfilled locally.
const assert=require('node:assert/strict');
const {chromium}=require('playwright-core');
const code=require('./source.cjs').replaceAll("mode:'closed'","mode:'open'");
const html=`<!doctype html><html><head><meta charset="utf-8"><title>Fixture</title>
<style>body{color:#aaa;background:linear-gradient(135deg,#30203d,#0a0a10);min-height:100vh;margin:0}
ytmusic-player-bar{display:block;padding:24px;height:86px}ytmusic-app{display:block}</style></head>
<body><ytmusic-app><ytmusic-nav-bar><div id="right-content"></div></ytmusic-nav-bar><ytmusic-player-bar id="player-bar"><span class="title">Deneme</span></ytmusic-player-bar>
<ytmusic-player style="display:block;width:420px;height:340px"><div id="song-image">Cover</div>
<div id="movie_player"><video></video><button class="ytp-skip-ad-button">Atla</button></div></ytmusic-player></ytmusic-app>
<script>
window.ytInitialPlayerResponse={adSlots:[{}],streamingData:{ok:true}};
const ids=['aaaaaaaaaaa','bbbbbbbbbbb','aaaaaaaaaaa'];
function make(videoId,selected=false){
  return {playlistPanelVideoRenderer:{videoId,title:{runs:[{text:'Parça '+videoId[0]}]},shortBylineText:{runs:[{text:'Test'}]},selected}}
}
let queue={items:[],repeatMode:'NONE',shuffleEnabled:false,nextQueueItemId:1},listeners=[],ad=false;
function emit(){listeners.forEach(f=>f())}
const store={subscribe:fn=>listeners.push(fn),getState:()=>({queue,player:{adPlaying:ad}}),
dispatch({type,payload}){
  const items=queue.items.slice();
  if(type==='SET_REPEAT')queue={...queue,repeatMode:payload};
  if(type==='ADD_ITEMS'){items.splice(payload.index,0,...payload.items);queue={...queue,items}}
  if(type==='REMOVE_ITEM'){items.splice(payload,1);queue={...queue,items}}
  emit();
}};
const state={useFactory:()=>({store})},ctrl={useClass:class{constructor(){
  this.queue={shuffle:()=>{queue={...queue,shuffleEnabled:!queue.shuffleEnabled};emit()}};
  this.playerApi={nextVideo:()=>window.moved=true,previousVideo:()=>window.moved=false};
}}};
new Map().set({name:'PLAYER_CONTROLLER_TOKEN'},ctrl);
new Map().set({name:'STATE_STORE_TOKEN'},state);
new ctrl.useClass();state.useFactory();
const m=document.querySelector('video');
Object.defineProperties(m,{duration:{value:180},readyState:{value:4},currentTime:{value:0,writable:true}});
window.loadQueue=()=>{queue={...queue,items:ids.map((id,i)=>make(id,i===1))};emit()};
window.snapshot=()=>({ids:queue.items.map(i=>i.playlistPanelVideoRenderer.videoId),
 index:queue.items.findIndex(i=>i.playlistPanelVideoRenderer.selected),repeat:queue.repeatMode,
 shuffle:queue.shuffleEnabled,pos:m.currentTime,volume:m.volume});
document.addEventListener('yt-navigate',e=>{
 queue={...queue,items:[make(e.detail.endpoint.watchEndpoint.videoId,true),make('zzzzzzzzzzz')]};emit();
 m.dispatchEvent(new Event('loadedmetadata'));
});
document.addEventListener('yt-action',e=>{
 const t=e.detail.args[1].queueAddEndpoint.queueTarget;
 const rows=window.failLookup?[]:(t.videoIds||[t.videoId]).map(id=>({content:make(id)}));
 e.detail.returnValue.push({ajaxPromise:Promise.resolve({data:{queueDatas:rows}})});
});
document.querySelector('.ytp-skip-ad-button').onclick=()=>window.skipped=true;
</script></body></html>`;
(async()=>{
const browser=await chromium.launch({channel:'msedge',headless:true});
try{
 const page=await browser.newPage({viewport:{width:1280,height:800},reducedMotion:'reduce'});
 page.setDefaultTimeout(4000);
 const errors=[];page.on('pageerror',e=>errors.push(e.message));
 const fixture={playerResponse:{adSlots:[1],playerAds:[1],adPlacements:[1],streamingData:{ok:true},videoDetails:{videoId:'aaaaaaaaaaa'}}};
 await page.route('**/*',r=>{
   const url=new URL(r.request().url());
   if(r.request().isNavigationRequest())return r.fulfill({contentType:'text/html',body:html});
   if(url.pathname.startsWith('/youtubei/'))return r.fulfill({json:fixture});
   if(url.hostname==='returnyoutubedislikeapi.com')return r.fulfill({headers:{'access-control-allow-origin':'*'},json:{likes:75,dislikes:25}});
   if(url.hostname==='lrclib.net')return r.fulfill({headers:{'access-control-allow-origin':'*'},json:[{trackName:'Parça b',artistName:'Test',duration:180,syncedLyrics:'[00:00.00]First line\n[00:18.00]<00:18.00>Lead<00:26.00>\n[00:20.00]<00:20.00>Second<00:28.00>\n[00:45.00]<00:45.00>One <00:52.00>two\n[01:10.00]Last line'}]});
   return r.fulfill({status:200,body:'[]'});
 });
 await page.addInitScript({content:code});
 await page.goto('https://music.youtube.com/');
 assert.deepEqual(await page.evaluate(()=>window.ytInitialPlayerResponse),{streamingData:{ok:true}});
 const btn=name=>page.getByRole('button',{name,exact:true});
 const box=name=>page.getByRole('checkbox',{name,exact:true});
 const click=async name=>btn(name).click();
 await click('Yamalar');
 assert.equal(await page.locator('ytmusic-nav-bar #ytmr-tools').count(),1);
 assert(await page.evaluate(()=>matchMedia('(prefers-reduced-motion: reduce)').matches));
 const animation=()=>page.locator('dialog').evaluate(el=>getComputedStyle(el).animationName);
 assert.equal(await animation(),'enter');
 await click('Performans');
 await box('Performans modu').check();
 assert.equal(await animation(),'none');
 assert(await box('Uygulama animasyonları').isDisabled());
 await box('Performans modu').uncheck();
 assert.equal(await animation(),'enter');
 await box('Uygulama animasyonları').uncheck();
 assert.equal(await animation(),'none');
 await box('Uygulama animasyonları').check();
 await click('Görünüm');
 await page.getByText('Oynatıcı bağlı').waitFor();
 const locales=require('../ui/locales.json');
 const choice=page.getByRole('combobox');
 assert.equal(Object.keys(locales).length,21);
 assert(!Object.hasOwn(locales,'ar'));
 for(const [id,d] of Object.entries(locales)){
   assert.deepEqual(Object.keys(d).sort(),Object.keys(locales.en).sort());
   assert(Object.values(d).every(v=>v.trim().length>0));
   await choice.selectOption(id);
   assert(await page.getByRole('heading',{name:d.appearance,exact:true}).isVisible(),id);
   assert(await box(d.glass).isChecked(),id);
   assert.equal(await page.getByRole('searchbox').getAttribute('placeholder'),d.search);
   assert.equal(await page.locator('dialog main').evaluate(e=>e.scrollWidth-e.clientWidth),0,id);
   if(id==='en' && process.env.SCREEN)await page.screenshot({path:process.env.SCREEN.replace('panel','english')});
 }
 await choice.selectOption('auto');
 console.log('Language switch and layout passed for all 21 locales.');
 if(process.env.SCREEN)await page.screenshot({path:process.env.SCREEN});
 const search=page.getByRole('searchbox');
 await search.fill('bulaniklik');
 assert.equal(await page.getByRole('slider',{name:'Bulanıklık',exact:true}).count(),1);
 assert.equal(await page.getByRole('slider',{name:'Cam menüler · Bulanıklık',exact:true}).count(),1);
 await search.fill('');
 await box('Yüzen cam oynatıcı').uncheck();
 assert.equal(await page.locator('ytmusic-player-bar').evaluate(e=>getComputedStyle(e).position),'static');
 await box('Yüzen cam oynatıcı').check();
 assert.equal(await page.locator('ytmusic-player-bar').evaluate(e=>getComputedStyle(e).position),'fixed');
 await click('Oturum ve sıra');
 await box('Sırayı kaydet').check();
 await box('Açılışta sırayı oynat').check();
 await click('Ses düzeyi');
 assert(await box('Kapak veya video üzerinde tekerlekle ses ayarı').isChecked());
 if(process.env.SCREEN)await page.screenshot({path:process.env.SCREEN.replace('panel','volume')});
 await box('Tekerlekle ses ayarı').check();
 await click('Kapat');
 const wheel=async(selector,delta,opts={})=>page.evaluate(({selector,delta,opts})=>{
   const e=new WheelEvent('wheel',{deltaY:delta,bubbles:true,cancelable:true,...opts});
   document.querySelector(selector).dispatchEvent(e);
   return [e.defaultPrevented,Math.round(m.volume*100)];
 },{selector,delta,opts});
 assert.deepEqual(await wheel('#song-image',100),[true,95]);
 assert.equal(await page.locator('#volumeMeter b').textContent(),'95%');
 const meter=page.locator('#volumeMeter');
 assert.equal(await meter.evaluate(el=>getComputedStyle(el).backgroundImage),'none');
 assert.deepEqual(await wheel('video',100,{shiftKey:true}),[true,94]);
 assert.deepEqual(await wheel('body',100),[false,94]);
 assert.deepEqual(await wheel('video',100,{ctrlKey:true}),[false,94]);
 await page.locator('#song-image').click({button:'middle'});
 assert.equal(await page.evaluate(()=>m.muted),true);
 assert.notEqual(await page.locator('#volumeMeter').evaluate(el=>getComputedStyle(el).backgroundImage),'none');
 await page.keyboard.press('Shift+M');
 assert.equal(await page.evaluate(()=>m.muted),false);
 assert.deepEqual(await wheel('video',-100),[true,99]);
 assert.deepEqual(await wheel('video',-100),[true,100]);
 await click('Yamalar');await box('Kaydırma yönünü ters çevir').check();await click('Kapat');
 assert.deepEqual(await wheel('#song-image',-100),[true,95]);
 assert.deepEqual(await wheel('#song-image',100),[true,100]);
 await click('Yamalar');await box('Kaydırma yönünü ters çevir').uncheck();await click('Kapat');
 await page.locator('#volumeMeter').waitFor({state:'hidden'});
 await page.evaluate(()=>{window.loadQueue();m.currentTime=47;m.dispatchEvent(new Event('timeupdate'));});
 await page.keyboard.press('Shift+R');
 await page.keyboard.press('Shift+R');
 await page.keyboard.press('Shift+S');
 const data=await page.evaluate(()=>snapshot());
 assert.deepEqual(data.ids,['aaaaaaaaaaa','bbbbbbbbbbb','aaaaaaaaaaa']);
 assert.equal(data.repeat,'ONE');assert.equal(data.shuffle,true);
 await page.reload();
 await page.waitForFunction(()=>snapshot().ids.length===3,null,{timeout:5500});
 const restored=await page.evaluate(()=>snapshot());
 console.log('restored',restored);
 assert.deepEqual(restored,data);
 await page.evaluate(()=>document.querySelector('ytmusic-player-bar').append(document.createElement('ytmusic-like-button-renderer')));
 await click('Yamalar');await click('Return YouTube Dislike');
 await box('Tahmini beğenmeme sayısı').check();
 await page.locator('#ytmr-votes').waitFor();
 assert.equal(await page.locator('#ytmr-votes').textContent(),'≈ 25');
 await box('Beğenmeme yüzdesini göster').check();
 assert.equal(await page.locator('#ytmr-votes').textContent(),'≈ 25.0%');
 await box('Tahmini beğenmeme sayısı').uncheck();
 assert.equal(await page.locator('#ytmr-votes').count(),0);
 await click('Oturum ve sıra');
 const queueDownload=page.waitForEvent('download');
 await click('JSON olarak kaydet · Oturum ve sıra');
 const queueFile=await (await queueDownload).path();
 assert.deepEqual(JSON.parse(require('node:fs').readFileSync(queueFile)).tracks.map(v=>v.id),data.ids);
 const queueUpload=page.waitForEvent('filechooser');
 await click('Yedek yükle · Oturum ve sıra');
 await (await queueUpload).setFiles(queueFile);
 await page.waitForTimeout(200);
 await click('Ekolayzır');
 assert.equal(await page.getByRole('slider').count(),12);
 await click('Bas');
 assert.equal(await page.getByRole('slider',{name:'32 Hz',exact:true}).inputValue(),'5');
 await page.evaluate(()=>Object.defineProperty(m,'currentSrc',{value:'blob:https://music.youtube.com/fixture'}));
 await box('Bu oturumda etkinleştir').check();
 await page.waitForTimeout(300);
 assert(await box('Bu oturumda etkinleştir').isChecked());
 await box('Mono ses').check();
 await box('Bu oturumda etkinleştir').uncheck();
 await click('Görünüm');
 await box('Kompakt yüzen oynatıcı').check();
 await click('Kapat');
 assert(await page.locator('#dock').isVisible());
 const repeatButton=page.locator('#dock .volumeButton + .loopButton');
 const modes=['NONE','ALL','ONE'];
 const first=modes.indexOf(await repeatButton.getAttribute('data-mode'));
 assert(first>=0);
 for(let step=1;step<=3;step++){
   await repeatButton.click();
   assert.equal(await repeatButton.getAttribute('data-mode'),modes[(first+step)%3]);
   assert.equal((await page.evaluate(()=>snapshot())).repeat,modes[(first+step)%3]);
 }
 const seekBar=page.locator('#dock .seekBar');
 await seekBar.hover();
 assert.equal(await page.locator('#dock .seekHint').textContent(),'1:30');
 await seekBar.evaluate(el=>{el.value=500;el.dispatchEvent(new Event('input'));});
 assert.equal(await page.evaluate(()=>m.currentTime),90);
 await page.evaluate(()=>m.currentTime=47);
 await page.locator('#dock .art').click();
 assert(!await page.locator('#dock').isVisible());
 await page.evaluate(()=>{document.querySelector('ytmusic-player-bar').dispatchEvent(new WheelEvent('wheel',{deltaY:1,deltaMode:1,bubbles:true,cancelable:true}))});
 assert.equal((await page.evaluate(()=>snapshot())).volume,.95);
 await page.keyboard.press('Shift+A');
 await page.evaluate(()=>m.currentTime=55);
 await page.keyboard.press('Shift+B');
 await page.evaluate(()=>{m.currentTime=56;m.dispatchEvent(new Event('timeupdate'));});
 assert.equal((await page.evaluate(()=>snapshot())).pos,47);
 await page.keyboard.press('Shift+X');
 assert.equal(await page.evaluate(async()=> (await fetch('https://ads.doubleclick.net/ad')).status),204);
 assert.equal(await page.evaluate(async()=> (await fetch('https://doubleclick.net.example.com/ad')).status),200);
 assert.equal(await page.evaluate(()=>{ad=true;m.dispatchEvent(new Event('timeupdate'));return !!window.skipped}),true);
 assert.equal(await page.evaluate(()=>m.muted),true);
 assert.equal(await page.evaluate(()=>{ad=false;m.dispatchEvent(new Event('timeupdate'));return m.muted}),false);
 await page.evaluate(()=>{m.muted=true;m.parentNode.classList.add('ad-showing')});
 assert.equal(await page.evaluate(()=>getComputedStyle(m).opacity),'0');
 await page.evaluate(()=>m.parentNode.classList.remove('ad-showing'));
 assert.equal(await page.evaluate(()=>m.muted),true);
 assert.equal(await page.evaluate(()=>getComputedStyle(m).opacity),'1');
 await page.evaluate(()=>{m.muted=false});
 const check=await page.evaluate(async()=>{
   const a=await fetch('/youtubei/v1/player?test=1'),b=a.clone();
   const x=await a.json(),y=JSON.parse(await b.text()),z=await (await fetch('/youtubei/v1/browse')).json();
   const xhr=await new Promise((resolve,reject)=>{
      const req=new XMLHttpRequest();req.open('GET','/youtubei/v1/player');req.onload=()=>resolve(JSON.parse(req.responseText));req.onerror=reject;req.send();
   });
   return [x,y,xhr,z];
 });
 for(const obj of check.slice(0,3)){
   assert.deepEqual(obj.playerResponse,{streamingData:{ok:true},videoDetails:{videoId:'aaaaaaaaaaa'}});
 }
 assert.deepEqual(check[3],fixture);
 await page.setViewportSize({width:480,height:126});
 await click('Sonraki');assert.equal(await page.evaluate(()=>window.moved),true);
 await click('Sesi kapat / aç');assert(await page.evaluate(()=>m.muted));
 await click('Sesi kapat / aç');assert(!await page.evaluate(()=>m.muted));
 const area=await page.locator('#mini .meta').boundingBox();
 await page.mouse.move(area.x+5,area.y+8);
 await page.mouse.down();await page.mouse.move(area.x+70,area.y+8);await page.mouse.up();
 assert.equal(await page.evaluate(()=>window.moved),false);
 await page.locator('#mini .meta').hover();
 await page.mouse.wheel(0,-100);
 await page.waitForFunction(()=>m.volume===1);
 if(process.env.MINI)await page.screenshot({path:process.env.MINI});
 await page.setViewportSize({width:860,height:540});
 await page.keyboard.press('Control+Alt+p');
 await click('Şarkı sözleri');
 await box('Şarkı sözlerini otomatik bul').check();
 await page.locator('#lyricsSource').filter({hasText:'LRCLIB'}).waitFor();
 await click('Kapat');
 assert(await page.locator('#words').isHidden());
 await page.evaluate(()=>{
   const p=document.createElement('ytmusic-player-page');
   p.innerHTML='<div id="side-panel" style="position:fixed;top:12px;right:50px;width:360px"><tp-yt-paper-tab aria-selected="false">Queue</tp-yt-paper-tab><tp-yt-paper-tab aria-selected="true">Lyrics</tp-yt-paper-tab><ytmusic-tab-renderer style="height:330px;display:block"><ytmusic-description-shelf-renderer style="display:block">Native</ytmusic-description-shelf-renderer></ytmusic-tab-renderer></div>';
   document.body.append(p);
   m.dispatchEvent(new Event('timeupdate'));
 });
 const panel=page.locator('#ytmr-synced');
 assert.equal(await panel.locator('.active').textContent(),'One two');
 assert.equal(await panel.locator('.active span').count(),2);
 assert(await page.locator('ytmusic-description-shelf-renderer').isHidden());
 await panel.locator('.studioOpen').click();
 assert(await panel.locator('dialog[open] .scroll').isVisible());
 await panel.locator('.addMoment').click();
 assert.equal(await panel.locator('.times button').first().textContent(),'0:47');
 await page.evaluate(()=>{m.currentTime=5});
 await panel.locator('.times button').first().click();
 assert.equal(await page.evaluate(()=>m.currentTime),47);
 await panel.locator('.times button').last().click();
 assert.equal(await panel.locator('.times button').count(),0);
 await page.evaluate(()=>{
   window.liveSamples=[];
   const original=window.__TAURI_INTERNALS__;
   window.__TAURI_INTERNALS__={invoke:async(name,{frame})=>{
     if(name!=='live_frame')return;
     const packet=JSON.parse(frame);
     liveSamples.push(packet);
     if(liveSamples.length===1)return ['aaaaaaaaaaa seek 0','bbbbbbbbbbb seek 22'];
     window.__TAURI_INTERNALS__=original;
     return null;
   }};
   window.dispatchEvent(new Event('ytmr-live'));
 });
 await page.waitForFunction(()=>window.liveSamples.length>=2);
 assert.deepEqual(await page.evaluate(()=>[liveSamples[0].id,liveSamples[0].lines[1][3],liveSamples[1].time,'lines' in liveSamples[1]]),['bbbbbbbbbbb',26,22,false]);
 await page.evaluate(()=>{m.currentTime=22;m.dispatchEvent(new Event('seeked'))});
 assert.equal(await panel.locator('.scroll .active').count(),2);
 await page.evaluate(()=>{m.currentTime=27;m.dispatchEvent(new Event('seeked'))});
 assert.equal(await panel.locator('.scroll .active').count(),1);
 await panel.locator('.scroll button').nth(3).dispatchEvent('click',{shiftKey:true});
 await panel.locator('dialog[open] .align').waitFor();
 assert.equal(await panel.locator('.scroll .active').last().textContent(),'One two');
 assert.equal(await page.evaluate(()=>JSON.parse(localStorage.getItem('ytmrust.v1.anchors'))[0].points[0][1]),27);
 await panel.locator('dialog[open] .align').click();
 assert.equal(await page.evaluate(()=>JSON.parse(localStorage.getItem('ytmrust.v1.anchors')).length),0);
 await panel.locator('.exit').click();
 await panel.locator('dialog .scroll').waitFor({state:'detached'});
 await page.evaluate(()=>{m.currentTime=47;m.dispatchEvent(new Event('seeked'))});
 const fill=()=>panel.locator('.active span').first().evaluate(s=>parseFloat(s.style.getPropertyValue('--fill')));
 assert(Math.abs(await fill()-28.57)<.1);
 await page.evaluate(()=>{m.currentTime=48.5;m.dispatchEvent(new Event('seeked'))});
 assert.equal(await fill(),50);
 await page.evaluate(()=>{
   Object.defineProperty(m,'paused',{value:false,configurable:true});
   m.dispatchEvent(new Event('play'));m.currentTime=49.2;
 });
 await page.waitForFunction(()=>parseFloat(document.querySelector('#ytmr-synced').shadowRoot.querySelector('.active span').style.getPropertyValue('--fill'))>59);
 await page.evaluate(()=>{
   Object.defineProperty(m,'paused',{value:true,configurable:true});
   m.dispatchEvent(new Event('pause'));m.currentTime=51;
 });
 await page.waitForTimeout(100);
 assert.equal(await fill(),60);
 await page.evaluate(()=>{m.currentTime=12;m.dispatchEvent(new Event('seeked'))});
 assert.equal(await panel.locator('.active span').count(),2);
 await page.evaluate(()=>{m.currentTime=.3;m.dispatchEvent(new Event('seeked'))});
 assert(await fill()>0&&await fill()<100);
 const rightClickLine=async n=>panel.locator('.scroll button').nth(n).dispatchEvent('contextmenu');
 await rightClickLine(0);
 assert.equal(await panel.locator('[data-range]').count(),1);
 await rightClickLine(1);
 assert.deepEqual(await panel.locator('[data-range]').allTextContents(),['First line','Lead','Second']);
 await rightClickLine(0);
 assert.equal(await panel.locator('[data-range]').count(),0);
 await panel.locator('.scroll button').last().click();
 assert.equal(await page.evaluate(()=>Math.floor(m.currentTime)),70);
 await page.evaluate(()=>{m.currentTime=47;m.dispatchEvent(new Event('timeupdate'));document.querySelectorAll('tp-yt-paper-tab')[1].setAttribute('aria-selected','false')});
 await panel.waitFor({state:'detached'});
 assert(await page.locator('ytmusic-description-shelf-renderer').isVisible());
 assert(await page.locator('#words').isHidden());
 // Start on Queue with no native lyric renderer. A later match must enable Lyrics.
 await page.evaluate(()=>{
   const side=document.querySelector('#side-panel');
   side.style.height='340px';
   side.querySelector('ytmusic-tab-renderer').remove();
   const [queueTab,lyricsTab]=side.querySelectorAll('tp-yt-paper-tab');
   queueTab.setAttribute('aria-selected','true');
   lyricsTab.setAttribute('disabled','');
   lyricsTab.setAttribute('aria-disabled','true');
   lyricsTab.style.pointerEvents='none';
   lyricsTab.style.display='inline-block';
   lyricsTab.style.width='100px';
   queue={...queue,items:[make('aaaaaaaaaaa',true)]};emit();
 });
 const alt=page.locator('#ytmr-lyrics-tab');
 await page.waitForTimeout(100);
 assert.equal(await alt.count(),0);
 await page.evaluate(()=>loadQueue());
 await alt.click();
 await panel.waitFor();
 assert.equal(await panel.locator('.active').textContent(),'One two');
 await page.locator('tp-yt-paper-tab').first().click();
 await panel.waitFor({state:'detached'});
 await alt.focus();await page.keyboard.press('Enter');
 await panel.waitFor();
 await page.evaluate(()=>{
   const tab=document.querySelectorAll('tp-yt-paper-tab')[1];
   tab.removeAttribute('disabled');tab.removeAttribute('aria-disabled');
 });
 await alt.waitFor({state:'detached'});
 await panel.waitFor({state:'detached'});
 assert.equal(await page.locator('[data-ytmr-covered]').count(),0);
 await click('Yamalar');await box('Sözleri oynatıcı üzerinde göster').check();await click('Kapat');
 assert.equal(await page.locator('#words .sung').textContent(),'One two');
 assert.equal(await page.locator('#words .sung span').count(),2);
 await page.evaluate(()=>{queue={...queue,items:[make('aaaaaaaaaaa',true)]};emit()});
 await page.locator('#words').waitFor({state:'hidden'});
 await page.evaluate(()=>loadQueue());
 await page.locator('#words').waitFor({state:'visible'});
 await click('Yamalar');
 await box('Şarkı sözlerini otomatik bul').uncheck();
 const upload=async(label,name,text)=>{
   const waiting=page.waitForEvent('filechooser');
   await click(label);
   await (await waiting).setFiles({name,mimeType:'text/plain',buffer:Buffer.from(text)});
 };
 await upload('LRC aç / SRT / VTT','demo.lrc','[00:00.00]one\n[00:45.00]two');
 await box('Sözleri oynatıcı üzerinde göster').waitFor();
 await page.waitForFunction(()=>JSON.parse(localStorage.getItem('ytmrust.v1.prefs')).lyrics===true);
 await click('Kapat');
 await page.evaluate(()=>m.dispatchEvent(new Event('timeupdate')));
 assert.equal(await page.locator('#words .sung').textContent(),'two');
 await click('Yamalar');await click('Yedekleme');
 const exported=page.waitForEvent('download');await click('JSON olarak kaydet');
 const json=JSON.parse(require('node:fs').readFileSync(await (await exported).path(),'utf8'));
 assert.equal(json.version,2);
 assert(!JSON.stringify(json).includes('aaaaaaaaaaa'));
 await upload('Yedek yükle','prefs.json',JSON.stringify({version:2,prefs:{...json.prefs,queue:false,sponsor:true,autoresume:false,blur:9999}}));
 await page.waitForTimeout(200);
 const preferences=await page.evaluate(()=>JSON.parse(localStorage.getItem('ytmrust.v1.prefs')));
 assert.equal(preferences.sponsor,false);assert.equal(preferences.queue,true);assert.equal(preferences.autoresume,true);
 assert.equal(preferences.blur,28);
 await click('Kapat');
 await page.reload();
 await page.evaluate(()=>window.failLookup=true);
 await page.waitForFunction(()=>snapshot().ids.length===2,null,{timeout:5500});
 await page.waitForTimeout(200);
 assert.deepEqual(await page.evaluate(()=>JSON.parse(localStorage.getItem('ytmrust.v1.queue')).map(t=>t.id)),data.ids);
 await click('Yamalar');await click('Oturum ve sıra');
 await box('Sırayı kaydet').uncheck();
 assert.equal(await page.evaluate(()=>localStorage.getItem('ytmrust.v1.queue')),null);
 await page.keyboard.press('Escape');
 await click('Yamalar');
 await choice.selectOption('en');
 await page.reload();
 await click('Patches');await click('Player');
 assert(await box('Remember repeat mode').isChecked());
 await click('Close');
 await page.evaluate(()=>localStorage.clear());
 const fallback=await browser.newPage();
 await fallback.route('**/*',r=>r.fulfill({contentType:'text/html',body:html}));
 await fallback.addInitScript({content:code.replace('"tr-TR"','"ar-EG"')});
 await fallback.goto('https://music.youtube.com/');
 assert(await fallback.getByRole('button',{name:'Patches'}).isVisible());
 await fallback.close();
 assert.deepEqual(errors,[]);
 console.log('Browser suite passed.');
}finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
