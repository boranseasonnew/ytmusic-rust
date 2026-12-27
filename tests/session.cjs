const vm = require('node:vm');
const assert = require('node:assert/strict');
const code = require('./source.cjs');
const data = new Map();
function launch(origin='https://music.youtube.com'){
  const page = {};
  const ctx = vm.createContext({
    top:page,window:page,location:{origin},
    URL, localStorage:{getItem:k=>data.get(k),setItem:(k,v)=>data.set(k,v),removeItem:k=>data.delete(k)},
    document:{readyState:'loading',addEventListener(){}},setTimeout(){},queueMicrotask:f=>f()
  });
  vm.runInContext('var before=Map.prototype.set',ctx);
  vm.runInContext(code,ctx);
  return ctx;
}
function connect(){
  const ctx=launch();
  vm.runInContext(`
    const q0={repeatMode:"NONE",items:["aaaaaaaaaaa","bbbbbbbbbbb","aaaaaaaaaaa"].map(videoId=>({playlistPanelVideoRenderer:{videoId}}))};
    let queue=q0,notify;
    const store={subscribe(fn){notify=fn},getState(){return {queue}},
    dispatch({type,payload}){if(type!=="SET_REPEAT")throw Error(type);queue={...queue,repeatMode:payload};notify()}};
    const provider={useFactory:()=>({store})};
    new Map().set({name:"PLAYER_CONTROLLER_TOKEN"},{useClass:class {}});
    new Map().set({name:"STATE_STORE_TOKEN"},provider);
    provider.useFactory();
  `,ctx);
  assert(vm.runInContext('before===Map.prototype.set',ctx));
  return ctx;
}
assert(vm.runInContext('before===Map.prototype.set',launch('https://accounts.google.com')));
const ctx=connect();
assert(!data.has('ytmrust.v1.queue'));
for(const mode of ['ONE','ALL','NONE']){
  vm.runInContext('store.dispatch({type:"SET_REPEAT",payload:"'+mode+'"})',ctx);
  assert.equal(vm.runInContext('queue.repeatMode',connect()),mode);
}
data.set('ytmrust.v1.prefs','{"queue":true}');
connect();
assert.deepEqual(JSON.parse(data.get('ytmrust.v1.queue')).map(x=>x.id),['aaaaaaaaaaa','bbbbbbbbbbb','aaaaaaaaaaa']);
console.log('Origin guard, hook cleanup, repeat modes, queue opt-in and ordering passed.');
