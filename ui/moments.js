// Store explicit time marks only. No track titles, lyric text or automatic history.
function moments(parent,clock){
  const id=loadedId;
  const box=element(parent,'div','',{class:'moments'});
  const bank=()=>{
    const saved=read('moments',[]);
    return Array.isArray(saved)?saved.filter(x=>Array.isArray(x)&&validId(x[0])&&Number.isFinite(x[1])&&x[1]>=0&&(x[2]===null||Number.isFinite(x[2])&&x[2]>x[1])).slice(-300):[];
  };
  const list=element(box,'div','',{class:'times'});
  const controls=element(box,'div','',{class:'actions'});
  const mark=element(controls,'button','＋ '+t('moment'),{type:'button',class:'addMoment'});
  const reset=element(controls,'button','A–B ×',{type:'button',title:t('clear')});
  const rounds=element(controls,'select','',{'aria-label':t('repeat')});
  for(const n of [0,2,3,5,10])element(rounds,'option',n?n+'×':'∞',{value:String(n)});
  const valid=()=>validId(id)&&loadedId===id&&!adActive()&&Number.isFinite(media()?.duration);
  function render(){
    list.replaceChildren();
    for(const [song,a,b] of bank().filter(x=>x[0]===id).sort((a,b)=>a[1]-b[1])){
      const chip=element(list,'div','');
      const jump=element(chip,'button',clock(a)+(b===null?'':' – '+clock(b)),{type:'button'});
      jump.onclick=()=>{
        if(!valid()||a>=media().duration)return;
        loopA=b===null?null:a;
        loopB=b===null?null:Math.min(b,media().duration);
        media().currentTime=a;
        loopRemaining=loopLimit;lyricsRefresh();
      };
      const remove=element(chip,'button','×',{type:'button',title:t('clear')+' '+clock(a)});
      remove.onclick=()=>{
        if(write('moments',bank().filter(x=>x[0]!==song||x[1]!==a||x[2]!==b)))render();
        else notice('error');
      };
    }
  }
  mark.onclick=()=>{
    if(!valid())return;
    const range=loopA!==null&&loopB!==null;
    const a=Math.floor((range?loopA:media().currentTime)*10)/10,b=range?loopB:null;
    const next=bank().filter(x=>x[0]!==id||x[1]!==a||x[2]!==b);
    if(next.length>=300||next.filter(x=>x[0]===id).length>=24){notice('error');return}
    if(write('moments',[...next,[id,a,b]]))render();else notice('error');
  };
  reset.onclick=()=>{command('clear');lyricsRefresh()};
  rounds.onchange=()=>{loopLimit=loopRemaining=Number(rounds.value)};
  render();
  let prior='';
  return ()=>{
    const key=[loopA,loopB,loopRemaining].join('|');
    if(key===prior)return;
    prior=key;
    reset.hidden=loopA===null;
    rounds.hidden=loopB===null;
    reset.textContent=loopA===null?'':clock(loopA)+(loopB===null?'':' – '+clock(loopB))+' ×';
    rounds.value=String(loopLimit);
    rounds.title=loopRemaining?String(loopRemaining)+'×':'∞';
  };
}
