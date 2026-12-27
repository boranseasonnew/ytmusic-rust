const assert=require('node:assert/strict');
const {chromium}=require('playwright-core');
const {pathToFileURL}=require('node:url');
// Two seconds of silence without external media.
const wav=Buffer.alloc(32044);
wav.write('RIFF');wav.writeUInt32LE(wav.length-8,4);wav.write('WAVEfmt ',8);
wav.writeUInt32LE(16,16);wav.writeUInt16LE(1,20);wav.writeUInt16LE(1,22);
wav.writeUInt32LE(8000,24);wav.writeUInt32LE(16000,28);
wav.writeUInt16LE(2,32);wav.writeUInt16LE(16,34);
wav.write('data',36);wav.writeUInt32LE(wav.length-44,40);
(async()=>{
 const browser=await chromium.launch({channel:'msedge',headless:true});
 try{
  const page=await browser.newPage({viewport:{width:660,height:550}});
  const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.addInitScript(d=>{window.localLabels=d;window.players=[];const Real=Audio;window.Audio=class extends Real{constructor(url){super(url);window.players.push(this)}}},require('../ui/locales.json').tr);
  await page.goto(pathToFileURL(__dirname+'/../ui/local.html').href);
  await page.setInputFiles('#files',['A.wav','B.wav'].map(name=>({name,mimeType:'audio/wav',buffer:wav})));
  await page.click('#toggle');
  await page.waitForFunction(()=>players.length===2 && players[1].volume>0 && players[0].volume<.75 && players[0].volume>0,null,{timeout:5000});
  await page.click('#toggle');
  assert(await page.evaluate(()=>players.every(m=>m.paused)));
  assert.equal(await page.textContent('#title'),'B.wav');
  assert.deepEqual(errors,[]);
  console.log('Two local files, overlapping gains and pause passed.');
 }finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
