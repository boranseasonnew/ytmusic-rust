'use strict';
const labels=window.labels,invoke=(name,args)=>window.__TAURI_INTERNALS__.invoke(name,args);
const statusLine=document.querySelector('p'),bar=document.querySelector('progress');
const ok=document.querySelector('#ok'),cancel=document.querySelector('#cancel');
document.querySelector('h1').textContent=labels.updates;
cancel.textContent=labels.close;
cancel.onclick=()=>window.close();
function error(){
  statusLine.textContent=labels.unavailable;
  bar.hidden=true;ok.hidden=false;ok.disabled=false;
  ok.textContent=labels.updates;ok.onclick=check;
  cancel.disabled=false;
}
async function check(){
  statusLine.textContent=labels.loading;ok.hidden=true;
  bar.hidden=false;bar.removeAttribute('value');
  try{
    const result=await invoke('check_release');
    bar.hidden=true;
    if(!result.newer){statusLine.textContent=labels.currentVersion+' · '+result.current;return;}
    const title=labels.newVersion+' · '+result.current+' → '+result.version;
    if(!result.installable){statusLine.textContent=title+' · '+labels.noPackage;return;}
    statusLine.textContent=title+' · '+(result.size/1048576).toFixed(1)+' MiB';
    cancel.textContent=labels.cancel;
    ok.textContent=labels.install;ok.hidden=false;
    ok.onclick=async event=>{
      if(!event.isTrusted||ok.disabled)return;
      ok.disabled=cancel.disabled=true;
      bar.hidden=false;bar.value=0;
      statusLine.textContent=labels.loading;
      window.progress=p=>{
        bar.value=Math.min(100,p);
        statusLine.textContent=p>100?labels.installing:labels.loading+' · '+p+'%';
      };
      try{await invoke('install_release',{version:result.version});}catch{error();}
    };
  }catch{error();}
}
check();
