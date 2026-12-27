// The graph is opt-in per session. Never attach to a cross-origin or encrypted media source.
const bands=[32,64,125,250,500,1000,2000,4000,8000,16000];
const audioProfiles={
  flat:[0,0,0,0,0,0,0,0,0,0],
  bass:[5,5,4,2,0,-1,0,1,1,1],
  voice:[-4,-3,-2,0,2,3,4,2,0,-1]
};
let levels=read('bands',audioProfiles.flat);
if(!Array.isArray(levels)||levels.length!==bands.length||!levels.every(n=>Number.isFinite(n)&&Math.abs(n)<=12))levels=audioProfiles.flat.slice();
let graph=null,effects=false;
function configureAudio(){
  if(!graph)return;
  const {ctx,filters,preamp,pan,mix}=graph;
  adjustFade(graph.media);
  const at=ctx.currentTime;
  filters.forEach((filter,i)=>filter.gain.setTargetAtTime(effects?levels[i]:0,at,.018));
  const headroom=effects?Math.max(0,...levels):0;
  preamp.gain.setTargetAtTime(10**(-headroom/20),at,.018);
  mix.channelCount=effects&&prefs.mono?1:2;
  pan.pan.setTargetAtTime(effects?prefs.balance/100:0,at,.018);
}
async function toggleAudio(enable){
  if(!enable){effects=false;configureAudio();return true;}
  const m=media();
  if(!m || m.readyState<1 || m.mediaKeys || adActive() || !m.currentSrc)return false;
  let sourceUrl;
  try{sourceUrl=new URL(m.currentSrc);}catch{return false;}
  if(sourceUrl.origin!==location.origin || !['https:','blob:'].includes(sourceUrl.protocol))return false;
  let ctx;
  try{
    if(graph && graph.media!==m){await graph.ctx.close();graph=null;}
    if(!graph){
      ctx=new AudioContext();
      await ctx.resume();
      if(ctx.state!=='running'){await ctx.close();return false;}
      const preamp=ctx.createGain(),mix=ctx.createGain(),pan=ctx.createStereoPanner();
      mix.channelCountMode='explicit';mix.channelCount=2;
      const envelope=ctx.createGain();preamp.connect(envelope);
      let link=envelope;
      const filters=bands.map(hz=>{
        const node=ctx.createBiquadFilter();
        node.type='peaking';node.frequency.value=hz;node.Q.value=1.35;
        link.connect(node);link=node;return node;
      });
      link.connect(mix);mix.connect(pan);pan.connect(ctx.destination);
      const input=ctx.createMediaElementSource(m);
      input.connect(preamp);
      graph={media:m,ctx,preamp,mix,pan,filters,input,envelope};
    }
    await graph.ctx.resume();
    effects=true;configureAudio();return true;
  }catch{
    if(ctx && !graph)await ctx.close().catch(()=>{});
    effects=false;configureAudio();return false;
  }
}

function adjustFade(m){
  if(!graph||graph.media!==m)return;
  const width=effects && !adActive() && Number.isFinite(m.duration)?Math.min(prefs.fade,m.duration/3):0;
  const gain=width>0?clamp(Math.min(m.currentTime,m.duration-m.currentTime)/width,0,1):1;
  if(graph.lastGain===gain)return;
  graph.lastGain=gain;
  graph.envelope.gain.setTargetAtTime(gain,graph.ctx.currentTime,.07);
}