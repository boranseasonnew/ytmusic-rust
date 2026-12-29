// Piecewise time correction. Keep the original rows immutable for cache reuse.
function retime(rows,points,duration){
  const anchors=points.map(([index,value])=>[rows[index]?.[0],value]).sort((a,b)=>a[0]-b[0]);
  if(!anchors.length)return rows;
  if(anchors.some(([x,y],i)=>!Number.isFinite(x)||!Number.isFinite(y)||y<0||y>=duration||
    i&&(anchors[i-1][0]>=x||anchors[i-1][1]>=y)))return null;
  if(anchors[0][0]>0&&anchors[0][1]>0)anchors.unshift([0,0]);
  anchors.push([duration,duration]);
  const map=time=>{
    const i=anchors.findIndex(([x])=>x>=time);
    if(i<0)return duration;
    if(!i)return clamp(time-anchors[0][0]+anchors[0][1],0,duration);
    const [x,y]=anchors[i-1],[u,v]=anchors[i];
    return y+(time-x)*(v-y)/(u-x);
  };
  return rows.map(([start,text,words,until])=>[map(start),text,(words||[]).map(([at,part])=>[map(at),part]),Number.isFinite(until)?map(until):undefined]);
}
let syncBase,syncView,syncKey,syncPoints=[];
function alignSource(m){
  if(!m||!Number.isFinite(m.duration)||!lrc.length||lrcId!==loadedId||!validId(loadedId))return;
  if(syncView===lrc&&syncKey?.startsWith(loadedId+'/'))return;
  syncBase=lrc;
  syncKey=[loadedId,Math.round(m.duration),lrc.length,Math.round(lrc.at(-1)[0]*100),Math.round(lrc[0][0]*100),lrc[0][1].length].join('/');
  const saved=read('anchors',[]);
  const found=Array.isArray(saved)&&saved.find(r=>r?.key===syncKey);
  syncPoints=Array.isArray(found?.points)?found.points.slice(0,40).filter(p=>Array.isArray(p)&&Number.isInteger(p[0])&&Number.isFinite(p[1])):[];
  const adjusted=retime(syncBase,syncPoints,m.duration);
  if(!adjusted)syncPoints=[];
  lrc=syncView=adjusted||syncBase;
}
function anchorLine(index){
  const m=media();
  if(!m||adActive()||!syncBase||syncView!==lrc||!syncKey?.startsWith(loadedId+'/'))return;
  let points=[];
  if(index!==null){
    const at=syncBase[index]?.[0];
    points=syncPoints.filter(([i])=>syncBase[i]?.[0]!==at);
    points.push([index,Math.round((m.currentTime+lyricOffset()/1000)*100)/100]);
  }
  const next=retime(syncBase,points,m.duration);
  if(!next||points.length>40){notice(t('error'));return}
  const saved=read('anchors',[]);
  const items=Array.isArray(saved)?saved.filter(s=>s?.key!==syncKey):[];
  if(points.length)items.push({key:syncKey,points});
  if(!write('anchors',items.slice(-150))){notice(t('error'));return}
  syncPoints=points;
  syncView=lrc=next;
  lyricsRefresh();
}
