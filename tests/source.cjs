const file = name=>require('node:fs').readFileSync(__dirname+'/../ui/'+name,'utf8');
module.exports=['(()=>{','"use strict";const deviceLanguage="tr-TR";const languages='+file('locales.json')+';',file('core.js'),file('ads.js'),file('lyrics.js'),file('volume.js'),file('playback.js'),file('audio.js'),'const theme='+JSON.stringify(file('theme.css'))+';',file('view.js'),'})();'].join('\n');
