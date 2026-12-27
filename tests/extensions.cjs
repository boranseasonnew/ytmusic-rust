const assert=require('node:assert/strict');
const vm=require('node:vm');
const fs=require('node:fs');
const code=fs.readFileSync(__dirname+'/../ui/extras.js','utf8');
const submissions=[];
const context=vm.createContext({
  window:{__TAURI_INTERNALS__:{invoke:async(name,data)=>{submissions.push({name,data});return [true,null]}}},
  loadedId:'aaaaaaaaaaa',validId:v=>/^[a-z]{11}$/.test(v),adActive:()=>context.ad,
  selection:()=>({videoId:'aaaaaaaaaaa',title:{runs:[{text:'Demo'}]},shortBylineText:{runs:[{text:'Artist'}]}}),
  m:{duration:60,currentTime:0,playbackRate:1},time:0
});
const run=src=>vm.runInContext(src,context);
run(code);
run('function step(n){for(let i=0;i<n;i++){time+=1000;m.currentTime++;countListen(m,time)}}');
run('step(40)');
assert.equal(submissions.length,0);
run('sharingFlags=[true,false];step(4);m.currentTime+=400;step(1);ad=true;step(20);ad=false;m.paused=true;step(12);m.paused=false;step(27)');
assert.equal(submissions.length,0);
run('step(2);step(10)');
assert.equal(submissions.length,1);
assert.equal(submissions[0].data.artist,'Artist');
assert.equal(run("cueRows('WEBVTT\\n\\n01:02.123 --> 01:03.000\\nFirst')[0][0]"),62.123);
assert.equal(run("cueRows('1\\n00:00:10,002 --> 00:00:12,001\\n<b>Test</b>')[0][1]"),'Test');
context.sample=JSON.stringify({version:1,tracks:[{id:'aaaaaaaaaaa',title:'demo',artist:'test'}]});
assert(run('parseQueueFile(sample)[0].selected'));
assert.throws(()=>run("parseQueueFile(sample.replace('aaaaaaaaaaa','https://bad'))"));
assert.throws(()=>run("parseQueueFile('{}')"));
console.log('Submission timing, disabled services, queue validation and captions passed.');
