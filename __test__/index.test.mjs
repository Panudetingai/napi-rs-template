import { test } from 'node:test'
import assert from 'node:assert/strict'
import { createRequire } from 'node:module'

const lib = createRequire(import.meta.url)('../index.js')

test('sum', () => {
  assert.equal(lib.sum(1, 2), 3)
})

test('divide throws on zero', () => {
  assert.equal(lib.divide(6, 3), 2)
  assert.throws(() => lib.divide(1, 0), /division by zero/)
})

test('sumAsync returns a Promise', async () => {
  assert.equal(await lib.sumAsync([1, 2, 3.5]), 6.5)
})

test('stats returns a plain object', () => {
  assert.deepEqual(lib.stats([1, 2, 3]), { count: 3, mean: 2 })
  assert.deepEqual(lib.stats([]), { count: 0, mean: 0 })
})

test('Counter class', () => {
  const c = new lib.Counter(5)
  assert.equal(c.increment(), 6)
  assert.equal(c.value, 6)
  assert.equal(new lib.Counter().value, 0)
})
