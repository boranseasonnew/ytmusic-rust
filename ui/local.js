// Standalone local origin. Files live only for the lifetime of this window.
'use strict';
const el=id=>document.getElementById(id);
const strings=window.localLabels;
document.documentElement.lang=strings.lang;
document.title=strings.local+' · ytmusic-rust';
for(const id of ['volTitle','crossfade','local'])el(id).textContent=strings[id];
for(const id of ['prev','next','toggle','add','seek'])el(id).setAttribute('aria-label',strings[id]||strings.positionLabel);
el('add').textContent='＋ '+strings.add;
el('title').textContent=strings.select;
const files=[];
let index=-1,active,outgoing,fadeStart=0,width=0,timer;
const clock=n=>Math.floor(n/60)+':'+String(Math.floor(n%60)).padStart(2,'0');
const message=text=>document.querySelector('footer').textContent=text;
function discard(player){
  if(!player)return;
  player.onended=player.ontimeupdate=player.onerror=null;
  player.pause();URL.revokeObjectURL(player.src);
  player.removeAttribute('src');player.load();
}
function endMix(){
  clearInterval(timer);
  discard(outgoing);outgoing=null;
  if(active)active.volume=el('volume').value/100;
}
function mix(){
  const f=outgoing?Math.min(1,Math.max(0,(outgoing.currentTime-fadeStart)/width)):1;
  const volume=el('volume').value/100;
  if(active)active.volume=volume*Math.sin(f*Math.PI/2);
  if(outgoing){
    outgoing.volume=volume*Math.cos(f*Math.PI/2);
    if(f>=1 || outgoing.ended)endMix();
  }
}
function update(){
  if(!active)return;
  const d=active.duration,now=active.currentTime;
  el('time').textContent=clock(now);
  el('length').textContent=Number.isFinite(d)?clock(d):'0:00';
  el('seek').value=d>0?1000*now/d:0;
  el('toggle').textContent=active.paused?'▶':'Ⅱ';
  const transition=Math.min(+el('fade').value,d/2);
  if(!outgoing && !active.paused && index+1<files.length && transition>0 && d-now<=transition && d-now>.1)start(index+1,true);
}
function start(i,blend=false){
  if(!files[i])return;
  message('');endMix();
  if(blend){
    outgoing=active;outgoing.onended=outgoing.ontimeupdate=null;
    fadeStart=outgoing.currentTime;width=outgoing.duration-fadeStart;
    timer=setInterval(mix,40);
  }else discard(active);
  index=i;
  const player=active=new Audio(URL.createObjectURL(files[i]));
  el('title').textContent=files[i].name;
  Array.from(el('tracks').children).forEach((b,n)=>b.setAttribute('aria-current',String(n===i)));
  player.ontimeupdate=player.onloadedmetadata=player.onplay=player.onpause=update;
  player.onended=()=>{endMix();if(files[index+1])start(index+1);else update();};
  mix();
  player.play().catch(()=>{if(active===player){endMix();message(strings.unavailable);update();}});
}
el('toggle').onclick=()=>{
  if(!active)return start(0);
  if(active.paused){
    outgoing?.play().catch(endMix);
    active.play().catch(()=>message(strings.unavailable));
  }else{active.pause();outgoing?.pause();}
};
el('prev').onclick=()=>start(Math.max(0,index-1));
el('next').onclick=()=>start(index+1);
el('seek').oninput=()=>{if(Number.isFinite(active?.duration)){endMix();active.currentTime=el('seek').value*active.duration/1000;}};
el('volume').oninput=()=>{el('level').textContent=el('volume').value+'%';mix();};
el('fade').oninput=()=>{el('seconds').textContent=el('fade').value+' s';if(+el('fade').value===0)endMix();};
el('add').onclick=()=>el('files').click();
el('files').onchange=()=>{
  for(const file of el('files').files){
    if(!file.type.startsWith('audio/')){message(strings.unavailable);continue;}
    const i=files.push(file)-1;
    const b=document.createElement('button');
    b.textContent=(i+1)+'   '+file.name;b.title=file.name;b.onclick=()=>start(i);
    el('tracks').append(b);
  }
  el('files').value='';
};
window.addEventListener('pagehide',()=>{endMix();discard(active);active=null;});
