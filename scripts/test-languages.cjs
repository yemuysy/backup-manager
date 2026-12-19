'use strict'
const assert = require('node:assert/strict')
const fs = require('node:fs')
const vm = require('node:vm')
const source = fs.readFileSync('ui/i18n.js','utf8')
const main = ['main','settings'].map(name=>fs.readFileSync('ui/'+name+'.js','utf8')).join('\n')

function load(language, saved) {
  return vm.runInNewContext(source + '\n;({locale, preference, messages, tr, fileCount})', {
    navigator: { language },
    localStorage: { getItem: () => saved }
  })
}

for (const system of ['zh','zh-CN','zh-Hant-TW','zh_HK','ZH-sg']) {
  assert.equal(load(system).locale, 'zh-CN')
  assert.equal(load(system, 'en').locale, 'en')
}
for (const system of ['en-US','ja-JP','de','']) {
  assert.equal(load(system, 'system').locale, 'en')
  assert.equal(load(system, 'zh-CN').locale, 'zh-CN')
}
assert.equal(load('zh-CN','unknown').preference,'system')
const en = load('en')
const zh = load('zh')
assert.equal(en.fileCount(1),'1 file')
assert.equal(zh.fileCount(8),'8 个文件')
const sample = '任务{count} $& Photos'
assert.ok(en.tr('removePrompt', {name:sample}).includes(sample))
assert.ok(zh.tr('removePrompt', {name:sample}).includes(sample))
for (const [, key] of main.matchAll(/(?:tr\('|data-msg=")(\w+)/g)) {
  assert.ok(en.messages[key], 'Missing key ' + key)
}
const fields = text => (text.match(/\{\w+\}/g)||[]).sort()
for (const [key, pair] of Object.entries(en.messages)) {
  assert.equal(pair.length,2,key)
  assert.ok(pair[0].trim() && pair[1].trim(),key)
  assert.deepEqual(fields(pair[0]),fields(pair[1]),key)
}
console.log('Verified locale fallback, overrides and',Object.keys(en.messages).length,'bilingual messages')
