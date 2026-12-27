// Input is a base64 PKCS#8 key on stdin. Never pass it in command arguments.
const {readFileSync,writeFileSync}=require('node:fs');
const {createPrivateKey,createPublicKey,sign}=require('node:crypto');
const {basename}=require('node:path');
const path=process.argv[2],name=basename(path);
if(name!=='ytmusic-rust_'+require('../package.json').version+'_x64-setup.exe')throw Error('Incorrect installer name');
const key=createPrivateKey({format:'der',type:'pkcs8',key:Buffer.from(readFileSync(0,'utf8').trim(),'base64')});
const pub=createPublicKey(key).export({format:'der',type:'spki'}).subarray(-32);
if(key.asymmetricKeyType!=='ed25519'||pub.toString('hex')!==readFileSync(__dirname+'/../src/update.pub','utf8').trim())throw Error('Wrong release key');
const message=Buffer.concat([Buffer.from(name+'\n'),readFileSync(path)]);
writeFileSync(path+'.sig',sign(null,message,key),{flag:'wx'});
