// Isolated DOM fixtures only. All browser requests are intercepted, including images.
const assert = require('node:assert/strict');
const {readFileSync} = require('node:fs');
const {chromium} = require('playwright-core');
const reader = readFileSync(require.resolve('../src/library_view.js'), 'utf8');
const avatar = 'https://yt3.googleusercontent.com/sample';
const cover = 'https://i.ytimg.com/sample';
const html = `<ytmusic-nav-bar><ytmusic-settings-button-renderer>
<button onclick="document.querySelector('#slot').innerHTML='<ytmusic-active-account-header-renderer><span id=account-name>QA</span></ytmusic-active-account-header-renderer>'">
<img src="${avatar}"></button></ytmusic-settings-button-renderer></ytmusic-nav-bar>
<div id="slot"></div><main><article><img src="${cover}">
<a href="/playlist?list=PLsample">Sample</a><a href="/browse/VLPLsample">Duplicate</a>
<a href="/browse/VLPLsecond">Second</a><a href="https://example.org/playlist?list=PLother">Other</a>
<a href="/watch?v=fixture_001">Song</a><a href="/channel/UCsample">Artist</a></article></main>`;
(async()=>{
 const browser=await chromium.launch({channel:'msedge',headless:true});
 try {
  const page=await browser.newPage({serviceWorkers:'block'});
  await page.route('**/*', r=>r.request().resourceType()==='document'
    ? r.fulfill({body:html,contentType:'text/html'}) : r.abort());
  const read=key=>page.evaluate(`(()=>{const fixture=false,expected=${JSON.stringify(key)};return (${reader})})()`);
  await page.goto('https://music.youtube.com/library/playlists');
  assert.equal((await read('lists')).avatar,avatar);
  const lists=await read('lists');
  assert.equal(lists.name,'QA');
  assert.deepEqual(lists.rows.map(r=>r[0]),['PLsample','PLsecond']);
  assert.equal(lists.rows[0][3],cover);
  assert.equal(await read('@home'),null);
  await page.locator('#account-name').evaluate(el=>el.innerText='sample@example.org');
  assert.equal((await read('lists')).name,'');
  for(const [route,key] of [['/','@home'],['/history','@history'],['/playlist?list=LM','LM']]){
   await page.goto('https://music.youtube.com'+route);
   assert.deepEqual((await read(key)).rows,[['fixture_001','Song','Artist',cover]]);
  }
  await page.goto('https://music.youtube.com/playlist?list=LM&list=PLother');
  assert.equal(await read('LM'),null);
  await page.goto('https://music.youtube.com/library/playlists?list=PLother');
  assert.equal(await read('lists'),null);

  await page.goto('https://music.youtube.com/library/playlists/');
  await page.locator('main').evaluate(el=>el.innerHTML=`
    <ytmusic-browse-response hidden><article><a href="/playlist?list=PLold123">Stale</a></article></ytmusic-browse-response>
    <ytmusic-browse-response>
      <ytmusic-grid-renderer>
        <ytmusic-two-row-item-renderer><a href="/playlist?list=LM">Likes</a></ytmusic-two-row-item-renderer>
        <ytmusic-continuation-item-renderer>Loading</ytmusic-continuation-item-renderer>
      </ytmusic-grid-renderer>
    </ytmusic-browse-response>`);
  const first=await read('lists');
  assert.deepEqual(first.rows.map(row=>row[0]),['LM']);
  assert.equal(first.pending,true);
  await page.locator('ytmusic-continuation-item-renderer').evaluate(el=>el.outerHTML=`
    <ytmusic-playlist-card-renderer>
      <a href="/browse/VLPLsecond/" title="Night"><img src="https://i.ytimg.com/second"></a>
      <a href="/playlist?list=PLsecond">Repeated</a>
    </ytmusic-playlist-card-renderer>
    <a href="/playlist/?list=PLthird">Day</a>
    <a href="/playlist?list=PLthird1&list=PLthird2">Ambiguous</a>
    <a href="https://person@music.youtube.com/playlist?list=PLperson">Wrong auth</a>
    <a href="/playlist?list=PLhidden" hidden>Hidden</a>`);
  const ready=await read('lists');
  assert.deepEqual(ready.rows.map(row=>row.slice(0,2)),[['LM','Likes'],['PLsecond','Night'],['PLthird','Day']]);
  assert.equal(ready.rows[1][3],'https://i.ytimg.com/second');
  assert.equal(ready.pending,false);
  assert.equal(ready.empty,false);
  await page.locator('main').evaluate(el=>el.insertAdjacentHTML('beforebegin',`
    <ytmusic-guide-renderer>
      <ytmusic-guide-entry-renderer><a href="/playlist?list=PLthird">Already shown</a></ytmusic-guide-entry-renderer>
      <ytmusic-guide-entry-renderer><a href="/browse/VLPLsaved"><span id=title>Saved</span> Pinned</a></ytmusic-guide-entry-renderer>
      <ytmusic-guide-entry-renderer><a href="/playlist?list=RDprivate">Auto mix</a></ytmusic-guide-entry-renderer>
      <ytmusic-guide-entry-renderer hidden><a href="/playlist?list=PLhidden">Old</a></ytmusic-guide-entry-renderer>
    </ytmusic-guide-renderer>`));
  const pinned=await read('lists');
  assert.equal(pinned.fragment,true);
  assert.deepEqual(pinned.rows.map(row=>row.slice(0,2)),[['LM','Likes'],['PLsecond','Night'],['PLthird','Day'],['PLsaved','Saved']]);
  await page.locator('ytmusic-guide-renderer').evaluate(el=>el.remove());
  await page.locator('main').evaluate(el=>el.innerHTML='<div>Loading</div>');
  assert.equal((await read('lists')).empty,false);
  await page.locator('main').evaluate(el=>el.innerHTML='<ytmusic-library-empty-state-renderer>Empty</ytmusic-library-empty-state-renderer>');
  assert.equal((await read('lists')).empty,true);

  await page.goto('https://music.youtube.com/playlist?list=PLsecond');
  await page.locator('main').evaluate(el=>el.innerHTML=`
    <ytmusic-playlist-shelf-renderer>
      <ytmusic-responsive-list-item-renderer>
        <img src="https://untrusted.invalid/nope">
        <ytmusic-responsive-list-item-flex-column-renderer><a href="/watch?v=fixture_002">In list</a></ytmusic-responsive-list-item-flex-column-renderer>
        <a href="/browse/UCtest">Band</a>
      </ytmusic-responsive-list-item-renderer>
    </ytmusic-playlist-shelf-renderer>
    <article><a href="/watch?v=fixture_003">Recommended</a></article>`);
  assert.deepEqual((await read('PLsecond')).rows,[['fixture_002','In list','Band','']]);
  assert.equal(await read('PLthird'),null);
  await page.goto('https://music.youtube.com/history');
  await page.locator('main').evaluate(el=>el.innerHTML=Array.from({length:302},(_,i)=>
    '<article><a href="/watch?v='+String(i).padStart(11,'0')+'">Item '+i+'</a></article>').join(''));
  assert.equal((await read('@history')).rows.length,300);
  await page.goto('https://example.org/library/playlists');
  assert.equal(await read('lists'),null);
  console.log('Offline profile, menu, cover, lazy lists, empty state, home, history, likes, 300-row cap, playlist isolation and origin checks passed.');
 } finally {await browser.close();}
})().catch(e=>{console.error(e); process.exitCode=1;});
