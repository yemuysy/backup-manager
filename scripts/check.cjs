const fs=require('node:fs'), assert=require('node:assert/strict'),vm=require('node:vm');
const read=f=>fs.readFileSync(f,'utf8');
const v=JSON.parse(read('tauri.conf.json')).version;
assert.equal(read('Cargo.toml').match(/^version\s*=\s*"([^"]+)/m)[1],v);
const dict=vm.runInNewContext(read('ui/i18n.js')+'\nmessages',{navigator:{language:'en'}});
assert.ok(dict.releaseCheck && dict.releaseOpen && dict.releaseRollback && dict.settings);
assert.equal(read('transfer/Cargo.toml').match(/^version\s*=\s*"([^"]+)/m)[1],v);
for(const [doc,locale] of [['README.md','en'],['README.zh-CN.md','zh-CN']]){
 const refs=[...read(doc).matchAll(/!\[([^\]]+)\]\((docs\/screenshots\/[^)]+)\)/g)];
 assert.ok(new Set(refs.map(m=>m[2])).size>=2,doc);
 for(const [,alt,path] of refs){
   assert.ok(alt && path.startsWith('docs/screenshots/'+locale+'/'));
   const b=fs.readFileSync(path);
   assert.ok(b.subarray(1,4).toString()==='PNG' && b.length>5000);
 }
}
console.log('Ready / 检查通过',v);
