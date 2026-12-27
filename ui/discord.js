'use strict';
const l=window.labels,yes=document.querySelector('#ok'),no=document.querySelector('#cancel');
document.querySelector('h1').textContent='Discord Rich Presence';
const line=document.querySelector('p');
line.textContent=l.discordConsent;
no.textContent=l.off;
yes.textContent=l.share;yes.hidden=false;
for(const btn of [yes,no])btn.onclick=async e=>{
  if(!e.isTrusted)return;
  yes.disabled=no.disabled=true;
  try{
    await window.__TAURI_INTERNALS__.invoke('set_discord_sharing',{enabled:btn===yes});
    window.close();
  }catch{line.textContent=l.error;yes.disabled=no.disabled=false;}
};