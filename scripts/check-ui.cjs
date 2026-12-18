'use strict'
const assert = require('node:assert/strict')
const fs = require('node:fs')

const report = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'))
console.log(report)
assert.ok(!report.exception, report.exception)
assert.deepEqual(report.languages, ['en', 'zh-CN'])
assert.equal(report.tiles, process.platform === 'win32' ? 4 : 3)
assert.ok(report.compose && report.sftp && report.win)
assert.equal(report.overflow, 0)
