import assert from 'node:assert/strict'
import { test } from 'node:test'
import { checkDue, installUpdate } from '../src/lib/update.ts'

test('Se vuelve a buscar cada 6 horas, o a la media hora si falló', () => {
  const minute = 60000
  assert.equal(checkDue(0, 359 * minute, false), false)
  assert.equal(checkDue(0, 360 * minute, false), true)
  assert.equal(checkDue(0, 29 * minute, true), false)
  assert.equal(checkDue(0, 30 * minute, true), true)
  // Setting the clock back must not stop the checks.
  assert.equal(checkDue(1000 * minute, 0, false), true)
})

function setup() {
  const state = { stage: 'available' }
  const calls = []
  const update = {
    async download() {
      calls.push('download')
    },
    async install() {
      calls.push('install')
    },
  }
  const renew = async () => {
    calls.push('check')
    return update
  }
  return {
    state,
    calls,
    update,
    run: (allowed = () => true) => installUpdate(update, state, allowed, renew),
  }
}

test('Una sola descarga e instalación aunque se pulse dos veces', async () => {
  const { state, calls, update, run } = setup()
  const verified = Promise.withResolvers()
  update.download = async (emit) => {
    calls.push('download')
    emit({ event: 'Started', data: { contentLength: 100 } })
    emit({ event: 'Progress', data: { chunkLength: 25 } })
    emit({ event: 'Progress', data: { chunkLength: 15 } })
    assert.equal(state.percent, 40)
    emit({ event: 'Progress', data: { chunkLength: 61 } })
    emit({ event: 'Finished' })
    return verified.promise
  }
  const pending = run()
  await run()
  assert.equal(state.percent, 100)
  assert.deepEqual(calls, ['download'])
  verified.resolve()
  await pending
  await run()
  assert.deepEqual(calls, ['download', 'install'])
})

test('Al aplazar el reinicio se conserva la descarga, incluso sin tamaño conocido', async () => {
  const { state, calls, update, run } = setup()
  let dialog = 1
  update.download = async (emit) => {
    calls.push('download')
    emit({ event: 'Started', data: {} })
    emit({ event: 'Progress', data: { chunkLength: 200 } })
    assert.equal(state.percent, undefined)
  }
  const pending = run(() => dialog === 1)
  dialog++
  await pending
  assert.deepEqual(calls, ['download'])
  assert.equal(state.stage, 'ready')
  await run()
  assert.deepEqual(calls, ['download', 'install'])
})

test('Un fallo de verificación impide instalar y permite volver a descargar', async () => {
  const { state, calls, update, run } = setup()
  const download = update.download
  update.download = async (emit) => {
    await download()
    emit({ event: 'Finished' })
    throw new Error('Invalid signature')
  }
  await run()
  assert.deepEqual(calls, ['download'])
  assert.equal(state.stage, 'downloadFailed')
  update.download = download
  await run()
  assert.deepEqual(calls, ['download', 'check', 'download', 'install'])
})

test('Si Windows bloquea el instalador, reintentar busca y descarga la actualización de nuevo', async () => {
  const { state, calls, update, run } = setup()
  const install = update.install
  update.install = async () => {
    await install()
    throw new Error('Could not start installer')
  }
  await run()
  assert.equal(state.stage, 'installFailed')
  update.install = install
  await run()
  assert.deepEqual(calls, ['download', 'install', 'check', 'download', 'install'])
})
