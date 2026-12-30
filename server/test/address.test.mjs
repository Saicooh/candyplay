import assert from 'node:assert/strict'
import { test } from 'node:test'
import { network, newCode } from '../src/address.ts'
import { CODE } from '../src/protocol.ts'

test('a network is an IPv4 address or an IPv6 /56', () => {
  assert.equal(network('203.0.113.7'), '203.0.113.7')
  assert.equal(network('2001:db8:1:ab02:3:4:5:6'), '2001:db8:1:ab00')
  assert.equal(network('2001:db8:1:abff::1'), '2001:db8:1:ab00')
  assert.equal(network('2001:0DB8:1:2::'), '2001:db8:1:0')
  assert.equal(network('2001:db8::1'), '2001:db8:0:0')
  assert.equal(network('::ffff:203.0.113.7'), '203.0.113.7')
  assert.equal(network('::1'), '0:0:0:0')
})

test('codes use every letter and none that can be confused', () => {
  const seen = new Set()
  for (let i = 0; i < 500; i++) {
    const code = newCode()
    assert.match(code, CODE)
    for (const letter of code) seen.add(letter)
  }
  assert.equal(seen.size, 31)
})
