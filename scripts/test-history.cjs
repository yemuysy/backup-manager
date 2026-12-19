'use strict'
const assert = require('node:assert/strict')
const fs = require('node:fs')
const vm = require('node:vm')
const main = fs.readFileSync('ui/main.js', 'utf8')
const setup = main.lastIndexOf('\ntranslateShell()')
assert.ok(setup > 0)
const source = fs.readFileSync('ui/i18n.js', 'utf8') + '\n' + main.slice(0, setup)

// Keep the production view, queued requests and selection checks. Substitute
// only the shell renderer and IPC boundary. Never request a real repository.
async function check() {
  S.tasks = [{id:'a',name:'Test',plain:false},{id:'b',name:'Copy',plain:true}]
  active = 'a'
  page = 'history'
  render = () => {token++; $('snaps').innerHTML = historyView()}
  const snapshot = 'a'.repeat(64)
  const rows = [{id:snapshot,time:'2026-01-02T00:30:00+08:00'}]
  let revision = 'v1', fail = false, calls = 0
  window.__TAURI__.core.invoke = async (_, {op,x}) => {
    if(op === 'state') return S
    assert.equal(op,'snapshots')
    calls++
    if(fail) throw Error('offline')
    return {rows,revision,page:x.page,total:101,pages:2}
  }
  render()
  await snapshotQueue
  const choice = snapshotChoice(snapshot,false)
  assert.deepEqual(restoreRequest(choice,'target'),{id:'a',snapshot,target:'target'})
  assert.throws(() => snapshotChoice(snapshot.slice(0,8),false))
  assert.throws(() => snapshotChoice(snapshot,true))
  snapshotPage = 2
  fail = true
  render()
  await snapshotQueue
  assert.ok($('snaps').innerHTML.includes(tr('retry')))
  assert.throws(() => restoreRequest(choice,'target'))

  // Same total, different revision while retrying the second page.
  fail = false
  revision = 'v2'
  await refresh()
  await snapshotQueue
  assert.ok($('snaps').innerHTML.includes(tr('historyChanged')))
  assert.ok(!$('snaps').innerHTML.includes('data-do="restore"'))
  assert.throws(() => snapshotChoice(snapshot,false))
  locale = locale === 'en' ? 'zh-CN' : 'en'
  render()
  await snapshotQueue
  assert.equal(calls,3)
  assert.ok($('snaps').innerHTML.includes(tr('historyReload')))
  restartHistory()
  await snapshotQueue
  assert.equal(snapshotPage,1)
  assert.throws(() => restoreRequest(choice,'target'))
  const current = snapshotChoice(snapshot,false)
  assert.equal(restoreRequest(current,'target').snapshot,snapshot)
  active = 'b'
  restartHistory()
  await snapshotQueue
  assert.throws(() => restoreRequest(current,'target'))
  assert.ok($('snaps').innerHTML.includes('data-do="browse"'))
  assert.equal(snapshotChoice(snapshot,true).id,'b')
}

async function run(){
  for(const language of ['en','zh-CN']){
    const snaps = {}
    await vm.runInNewContext(source + '\n;(' + check.toString() + ')()', {
      assert, navigator:{language}, window:{__TAURI__:{core:{}}},
      document:{addEventListener(){}, getElementById(){return snaps}}
    })
  }
  console.log('Snapshot paging and selection passed / 分页与快照选择通过')
}
run().catch(error => {console.error(error); process.exitCode = 1})
