import assert from 'node:assert/strict'
import { test } from 'node:test'
import { MAX_GUESTS, MAX_PEOPLE } from '../src/protocol.ts'
import { Room, TOGETHER, WAIT } from '../src/room.ts'
import { Party, watching } from './party.mjs'

test('nobody starts until everybody has loaded the episode, and then all start at the same instant', () => {
  const party = new Party()
  const [a, b] = [party.join(), party.join()]
  party.send('host', 'media', { after: 0, info: 'episode1', play: true })
  assert.equal(party.state.phase, 'waiting')
  assert.deepEqual(party.state.waitingFor.sort(), ['host', a, b].sort())
  party.ready('host', a)
  party.wait(4000)
  assert.equal(party.state.phase, 'waiting')
  assert.equal(party.position, 0)
  assert.deepEqual(party.state.waitingFor, [b])

  party.ready(b)
  assert.equal(party.state.phase, 'playing')
  assert.ok(party.state.at > party.now, 'the start is announced before it happens')
  for (const id of ['host', a, b]) assert.deepEqual(party.last(id, 'state').state, party.state)
  const { at } = party.state
  party.wait(at - party.now + 5000)
  assert.equal(party.position, 5000)
})

test('a slow connection gets the start message in time', () => {
  const party = new Party()
  const a = party.join()
  party.room.live.get('host').rtt = 20
  party.room.live.get(a).rtt = 600
  party.send('host', 'media', { after: 0, info: 'episode1', play: true })
  party.ready()
  assert.equal(party.state.at - party.now, 900)
})

test('a seek waits for everybody and keeps where it came from', () => {
  const { party, ids } = watching()
  party.send(ids[0], 'seek', { media: 1, position: 600_000 })
  assert.equal(party.state.phase, 'waiting')
  assert.deepEqual({ ...party.state.last, n: 0 }, { n: 0, kind: 'seek', by: ids[0], from: 10_000 })
  party.ready('host', ids[0])
  assert.equal(party.state.phase, 'waiting')
  party.ready(ids[1])
  assert.equal(party.state.phase, 'playing')
  assert.equal(party.state.position, 600_000)
})

test('a seek with `go` takes the room along without stopping it', () => {
  const { party, ids } = watching()
  const { hold } = party.state
  party.room.live.get(ids[0]).rtt = 200
  party.send(ids[0], 'seek', { media: 1, position: 600_000, go: true })
  assert.equal(party.state.phase, 'playing')
  assert.equal(party.state.hold, hold)
  assert.equal(party.position, 600_100)
  assert.deepEqual({ ...party.state.last, n: 0 }, { n: 0, kind: 'seek', by: ids[0], from: 10_000 })
  party.wait(1000)
  assert.equal(party.position, 601_100)
  // Someone who can't play from there still stops it.
  party.send(ids[1], 'status', { hold, player: 'loading' })
  assert.equal(party.state.phase, 'waiting')
  // While the room is stopped, everybody has to load the new point.
  party.send('host', 'seek', { media: 1, position: 5000, go: true })
  assert.equal(party.state.phase, 'waiting')
  assert.equal(party.state.hold, hold + 2)
  party.send('host', 'pause', { media: 1 })
  party.send('host', 'seek', { media: 1, position: 9000, go: true })
  assert.equal(party.state.phase, 'paused')
})

test('a ready for the previous seek does not count for the next one', () => {
  const { party, ids } = watching(1)
  party.send('host', 'seek', { media: 1, position: 100_000 })
  const old = party.state.hold
  party.send('host', 'seek', { media: 1, position: 200_000 })
  party.send(ids[0], 'status', { hold: old, player: 'ready' })
  party.ready('host')
  assert.equal(party.state.phase, 'waiting')
  assert.deepEqual(party.state.waitingFor, ids)
})

test('someone who never loads holds the room for a while, not for good', () => {
  const { party, ids } = watching()
  party.send('host', 'seek', { media: 1, position: 60_000 })
  party.ready('host', ids[0])
  party.wait(WAIT.seek - 1)
  assert.equal(party.state.phase, 'waiting')
  party.wait(1)
  assert.equal(party.state.phase, 'playing')

  // Nor does the next seek wait for them again.
  party.send('host', 'seek', { media: 1, position: 90_000 })
  party.ready('host', ids[0])
  assert.equal(party.state.phase, 'playing')

  // Once they catch up and some time passes, they count as everyone else.
  party.ready(ids[1])
  party.send(ids[1], 'status', { hold: party.state.hold, player: 'loading' })
  assert.equal(party.state.phase, 'playing')
  party.ready(ids[1])
  party.wait(WAIT.skip)
  party.send('host', 'seek', { media: 1, position: 30_000 })
  party.ready('host', ids[0])
  assert.equal(party.state.phase, 'waiting')

  // A new episode starts from scratch.
  party.wait(WAIT.seek)
  assert.equal(party.state.phase, 'playing')
  party.send('host', 'media', { after: 1, info: 'episode2', play: true })
  party.ready('host', ids[0])
  assert.deepEqual(party.state.waitingFor, [ids[1]])
})

test('the room never starts for nobody', () => {
  const party = new Party()
  const a = party.join()
  party.send('host', 'media', { after: 0, info: 'episode1', play: true })
  party.wait(40_000)
  assert.equal(party.state.phase, 'waiting')
  assert.deepEqual(party.state.waitingFor, ['host', a])
  // The time is up, so the first one to be ready starts it.
  party.ready(a)
  assert.equal(party.state.phase, 'playing')
  assert.equal(party.position, 0)
  // And that person counts from then on: only the one who was missing is skipped.
  party.ready('host')
  party.wait(5000)
  party.send(a, 'status', { hold: party.state.hold, player: 'loading' })
  assert.equal(party.state.phase, 'waiting')
})

test('a new episode gets its 30 seconds even if somebody presses play or skips the opening', () => {
  for (const type of ['play', 'seek', 'check']) {
    const party = new Party()
    const slow = party.join()
    party.send('host', 'media', { after: 0, info: 'episode1', play: type === 'seek' })
    party.wait(1000)
    if (type === 'check') {
      party.send('host', 'check', { on: true })
      for (const id of ['host', slow]) party.send(id, 'prepared', { on: true })
    } else party.send('host', type, { media: 1, ...(type === 'seek' && { position: 90_000 }) })
    party.ready('host')
    party.wait(WAIT.media - 1001)
    assert.equal(party.state.phase, 'waiting', type)
    party.wait(1)
    assert.equal(party.state.phase, 'playing', type)
    // A later seek goes back to the short wait.
    party.wait(WAIT.skip)
    party.send('host', 'seek', { media: 1, position: 0 })
    party.ready('host')
    party.wait(WAIT.seek)
    assert.equal(party.state.phase, 'playing', type)
  }
})

test('the host can start without those who are missing', () => {
  const { party, ids } = watching()
  party.send('host', 'seek', { media: 1, position: 60_000 })
  party.ready('host')
  party.send(ids[0], 'play', { media: 1, force: true })
  assert.deepEqual(party.errors(ids[0]), ['forbidden'])
  assert.equal(party.state.phase, 'waiting')
  party.send('host', 'play', { media: 1, force: true })
  assert.equal(party.state.phase, 'playing')
})

test('a full room hears about those who are ready in groups, and starts at once with the last one', () => {
  const { party, ids } = watching(MAX_PEOPLE - 1)
  const states = () =>
    party.inbox
      .get('host')
      .filter((m) => m.type === 'state')
      .map((m) => m.state)
  party.wait(TOGETHER)
  const before = states().length
  party.send('host', 'seek', { media: 1, position: 600_000 })
  assert.equal(states().length, before + 1)
  const [last, ...others] = ids
  party.ready('host', ...others)
  assert.equal(states().length, before + 1)
  const { writes } = party
  party.wait(TOGETHER)
  assert.equal(states().length, before + 2)
  assert.equal(party.writes, writes, 'there is nothing new to store')
  assert.deepEqual(states().at(-1).waitingFor, [last])
  party.ready(last)
  assert.equal(states().at(-1).phase, 'playing')
  party.wait(1000)
  assert.equal(states().length, before + 3)

  // In a pause, being at the new point changes nothing that the others can see.
  party.send('host', 'pause', { media: 1 })
  party.ready()
  party.wait(1000)
  assert.equal(states().length, before + 4)
})

test('a trickle of reports does not put off the news', () => {
  const { party, ids } = watching(9)
  party.send('host', 'seek', { media: 1, position: 600_000 })
  const heard = () => party.inbox.get('host').filter((m) => m.type === 'state').length
  const before = heard()
  for (const id of ids.slice(0, 8)) {
    party.ready(id)
    party.wait(TOGETHER * 0.6)
  }
  assert.equal(heard(), before + 4)
})

test('a room that comes back from its file counts everybody as dropped from then on', () => {
  const { party, ids } = watching()
  party.wait(1000)
  const now = party.now + 60_000
  const room = Room.load(JSON.parse(party.stored), [], [], party.out, now)
  assert.equal(room.deadline(now), now + TOGETHER)
  room.tick(now + TOGETHER)
  assert.equal(room.dirty, true)
  assert.deepEqual(
    room.saved.people.map(({ id, goneAt }) => [id, goneAt]),
    ['host', ...ids].map((id) => [id, now]),
  )
})

test('changes without end go out in groups, and nothing is lost', () => {
  const p = new Party()
  p.join()
  p.send('host', 'media', { after: 0, info: 'episode1' })
  const told = () => p.inbox.get('guest1').filter((m) => m.type === 'state').length
  const before = told()
  const writes = p.writes
  // Two people dragging the position as fast as the server lets them, for ten seconds.
  for (let i = 1; i <= 200; i++) {
    p.send('host', 'seek', { media: 1, position: i * 1000 })
    p.wait(50)
  }
  p.wait(200)
  assert.ok(told() - before <= 160, `${told() - before} states`)
  assert.ok(p.writes - writes <= 160, `${p.writes - writes} writes`)
  assert.equal(p.inbox.get('guest1').at(-1).state.position, 200_000)
  assert.equal(JSON.parse(p.stored).position, 200_000)

  // By hand, everything goes out at once.
  p.wait(10_000)
  for (let i = 0; i < 10; i++) {
    const seen = told()
    p.send('host', 'seek', { media: 1, position: i })
    assert.equal(told(), seen + 1)
    p.wait(150)
  }
})

test('what cannot wait takes along what was waiting', () => {
  const { party, ids } = watching()
  const heard = () => party.inbox.get('host').filter((m) => m.type === 'state').length
  const know = () => party.last('host', 'state').state
  party.send(ids[0], 'status', { hold: party.state.hold, player: 'ready', match: 'different' })
  party.drop(ids[1])
  const before = heard()
  assert.equal(know().people[1].match, 'same')
  party.send(ids[0], 'status', { hold: party.state.hold, player: 'loading', match: 'different' })
  assert.equal(know().phase, 'waiting')
  assert.deepEqual(know().waitingFor, ['host', ids[0]])
  assert.deepEqual([know().people[1].match, know().people[2].here], ['different', false])
  party.wait(TOGETHER)
  assert.equal(heard(), before + 1)
})

test('everybody dropping and coming back is told and stored in a few steps', () => {
  const { party, ids } = watching(MAX_PEOPLE - 1)
  const tokens = ids.map((id) => party.last(id, 'welcome').token)
  party.wait(1000)
  const { writes } = party
  const heard = () => party.inbox.get('host').filter((m) => m.type === 'state').length
  const before = heard()
  for (const id of ids) party.drop(id)
  assert.deepEqual([party.writes, heard()], [writes, before])
  party.wait(TOGETHER)
  assert.deepEqual([party.writes, heard()], [writes + 1, before + 1])
  assert.ok(ids.every((id) => party.room.saved.people.find((p) => p.id === id).goneAt))
  ids.forEach((id, i) => party.back(id, tokens[i]))
  party.wait(TOGETHER)
  assert.deepEqual([party.writes, heard()], [writes + 2, before + 2])
  assert.ok(party.last('host', 'state').state.people.every((p) => p.here))
  // What comes next is only told.
  party.ready()
  party.wait(TOGETHER)
  assert.deepEqual([party.writes, heard()], [writes + 2, before + 3])
})

test('someone stalling stops everybody at the same point', () => {
  const { party, ids } = watching()
  party.send(ids[1], 'status', { hold: party.state.hold, player: 'loading', match: 'same' })
  assert.equal(party.state.phase, 'waiting')
  assert.equal(party.state.position, 10_000)
  assert.equal(party.state.last.kind, 'stall')
  assert.equal(party.state.last.by, ids[1])
  party.wait(2000)
  assert.equal(party.position, 10_000)
  party.ready()
  assert.equal(party.state.phase, 'playing')
})

test('someone who stalls again and again stops the others only now and then', () => {
  const { party, ids } = watching()
  let count = 0
  for (let i = 0; i < 60; i++) {
    party.wait(8000)
    party.send(ids[0], 'status', { hold: party.state.hold, player: 'loading' })
    if (party.state.phase === 'waiting') count++
    party.wait(1300)
    party.ready()
  }
  assert.ok(count >= 5 && count <= 10, `${count} stops in ten minutes`)
  // Coming back doesn't clear it.
  party.send(ids[0], 'status', { hold: party.state.hold, player: 'loading' })
  party.send(ids[0], 'status', { hold: party.state.hold, player: 'ready' })
  party.send(ids[0], 'status', { hold: party.state.hold, player: 'loading' })
  const { token } = party.last(ids[0], 'welcome')
  party.drop(ids[0])
  party.back(ids[0], token)
  party.send('host', 'seek', { media: 1, position: 0 })
  party.ready('host', ids[1])
  assert.equal(party.state.phase, 'playing')
})

test('nobody watching alone loses part of the episode to a slow source', () => {
  const { party, ids } = watching(1)
  party.send(ids[0], 'status', { hold: party.state.hold, player: 'away' })
  for (let i = 0; i < 4; i++) {
    party.send('host', 'status', { hold: party.state.hold, player: 'loading' })
    const { position } = party
    party.wait(12_000)
    assert.equal(party.position, position)
    party.ready('host')
    party.wait(5000)
  }
})

test('someone who arrives late does not stop the ones watching', () => {
  const { party } = watching()
  const late = party.join()
  assert.equal(party.state.phase, 'playing')
  party.send(late, 'status', { hold: party.state.hold, player: 'loading' })
  assert.equal(party.state.phase, 'playing')
  party.wait(3000)
  party.ready(late)
  assert.equal(party.state.phase, 'playing')
  assert.equal(party.position, 13_000)
})

test('leaving the player does not hold the room', () => {
  const { party, ids } = watching()
  party.send(ids[0], 'status', { hold: party.state.hold, player: 'away' })
  assert.equal(party.state.phase, 'playing')
  party.send('host', 'seek', { media: 1, position: 60_000 })
  party.ready('host', ids[1])
  assert.equal(party.state.phase, 'playing')
})

test('the room pauses when nobody is left at the player', () => {
  const { party, ids } = watching(1)
  party.send('host', 'status', { hold: party.state.hold, player: 'away' })
  assert.equal(party.state.phase, 'playing')
  party.send(ids[0], 'status', { hold: party.state.hold, player: 'away' })
  assert.equal(party.state.phase, 'paused')
  assert.equal(party.position, 10_000)
})

test('the episode stays where the last person at the player left it', () => {
  // The only one watching drops, with somebody else in the room.
  const alone = watching(1)
  alone.party.send(alone.ids[0], 'status', { hold: alone.party.state.hold, player: 'away' })
  alone.party.drop('host')
  alone.party.wait(60_000)
  assert.equal(alone.party.position, 10_000)

  // Somebody dropped long ago, and now the last one leaves.
  const { party, ids } = watching(1)
  party.drop(ids[0])
  party.wait(180_000)
  party.send('host', 'leave')
  assert.equal(party.state.phase, 'paused')
  assert.equal(party.position, 190_000)

  // A computer went to sleep, and the server noticed a minute later.
  const asleep = watching(0).party
  asleep.wait(60_000)
  asleep.drop('host', 55_000)
  assert.equal(asleep.state.phase, 'paused')
  assert.equal(asleep.position, 15_000)
})

test('two people pressing "next" at once move one episode, not two', () => {
  const { party, ids } = watching()
  party.send(ids[0], 'media', { after: 1, info: 'episode2', play: true })
  party.send(ids[1], 'media', { after: 1, info: 'episode2', play: true })
  assert.equal(party.state.media.n, 2)
  assert.deepEqual(party.errors(ids[1]), ['stale'])
})

test('nothing from the previous episode reaches the new one', () => {
  const { party, ids } = watching()
  const { hold } = party.state
  party.send('host', 'media', { after: 1, info: 'episode2', play: true })
  assert.equal(party.position, 0)
  party.send(ids[0], 'seek', { media: 1, position: 1_400_000 })
  party.send(ids[0], 'pause', { media: 1, position: 1_400_000 })
  assert.equal(party.position, 0)
  assert.equal(party.state.phase, 'waiting')
  party.send(ids[0], 'status', { hold, player: 'ready' })
  assert.ok(party.state.waitingFor.includes(ids[0]))
  party.send(ids[0], 'status', { hold, player: 'away' })
  assert.ok(party.state.waitingFor.includes(ids[0]))
})

test('a pause keeps the frame that the person saw, unless it is far from the room', () => {
  const { party, ids } = watching()
  party.send(ids[0], 'pause', { media: 1, position: 9700 })
  assert.equal(party.position, 9700)
  party.send(ids[0], 'play', { media: 1 })
  party.ready()
  party.wait(party.state.at - party.now + 300)
  party.send(ids[0], 'pause', { media: 1, position: 500_000 })
  assert.equal(party.position, 10_000)
})

test('changing the speed does not move the position', () => {
  const { party } = watching()
  party.send('host', 'rate', { media: 1, rate: 1.5 })
  assert.equal(party.position, 10_000)
  party.wait(2000)
  assert.equal(party.position, 13_000)
  party.send('host', 'pause', { media: 1 })
  party.send('host', 'rate', { media: 1, rate: 1 })
  party.wait(5000)
  assert.equal(party.position, 13_000)
})

test('playing again during a countdown skips it', () => {
  const { party } = watching()
  party.send('host', 'pause', { media: 1 })
  party.ready()
  party.send('host', 'play', { media: 1, in: 5000 })
  assert.equal(party.state.at - party.now, 5000)
  party.wait(1000)
  assert.equal(party.position, 10_000)
  party.send('host', 'play', { media: 1 })
  assert.ok(party.state.at - party.now <= 1500)
})

test('several people pressing play do not delay the start or cancel a countdown', () => {
  const { party, ids } = watching(3)
  const pause = () => (party.send('host', 'pause', { media: 1 }), party.ready())
  pause()
  party.send('host', 'play', { media: 1 })
  const { at, last } = party.state
  for (const id of ids) {
    party.wait(100)
    party.send(id, 'play', { media: 1 })
  }
  assert.deepEqual([party.state.at, party.state.last], [at, last])

  party.wait(5000)
  pause()
  party.send('host', 'play', { media: 1, in: 3000 })
  const countdown = party.state.at
  party.wait(100)
  party.send(ids[0], 'play', { media: 1, in: 3000 })
  assert.equal(party.state.at, countdown)
})

test('times are whole milliseconds', () => {
  const party = new Party()
  party.room.live.get('host').rtt = 333.3
  party.send('host', 'media', { after: 0, info: 'episode1', play: true, position: 10.6 })
  party.ready()
  assert.ok(Number.isInteger(party.state.at) && Number.isInteger(party.state.position))
  party.send('host', 'pause', { media: 1 })
  party.ready()
  party.send('host', 'play', { media: 1, in: 1000.7 })
  assert.ok(Number.isInteger(party.state.at))
})

test('in the waiting room, the episode starts with a countdown once everybody is prepared', () => {
  const party = new Party()
  const a = party.join()
  party.send('host', 'media', { after: 0, info: 'episode1' })
  party.send('host', 'check', { on: true })
  party.ready()
  party.send(a, 'play', { media: 1 })
  assert.deepEqual(party.errors(a), ['checking'])
  party.send(a, 'prepared', { on: true })
  assert.equal(party.state.phase, 'paused')
  party.send('host', 'prepared', { on: true })
  assert.equal(party.state.phase, 'playing')
  assert.equal(party.state.at - party.now, 3000)
  assert.equal(party.state.check, false)
})

test('everybody prepared without the episode open does not start it', () => {
  const party = new Party()
  const a = party.join()
  party.send('host', 'media', { after: 0, info: 'episode1' })
  party.send('host', 'check', { on: true })
  for (const id of ['host', a]) {
    party.send(id, 'status', { hold: party.state.hold, player: 'away' })
    party.send(id, 'prepared', { on: true })
  }
  assert.equal(party.state.phase, 'paused')
  assert.equal(party.state.check, true, 'the waiting room stays open')
  party.ready('host')
  assert.equal(party.state.phase, 'playing')
  assert.equal(party.state.at - party.now, 3000)
})

test('the waiting room gives someone who drops time to come back', () => {
  const { party, ids } = watching()
  party.send('host', 'check', { on: true })
  party.ready()
  const { token } = party.last(ids[1], 'welcome')
  for (const id of ['host', ids[0]]) party.send(id, 'prepared', { on: true })
  party.drop(ids[1])
  party.wait(2000)
  assert.equal(party.state.check, true)
  party.back(ids[1], token)
  assert.equal(party.state.check, true)
  party.drop(ids[1])
  party.wait(WAIT.gone)
  assert.equal(party.state.phase, 'playing')
})

test('two people lost at once do not start the waiting room for the one who is left', () => {
  for (const reverse of [false, true]) {
    const { party, ids } = watching()
    party.send('host', 'check', { on: true })
    party.ready()
    for (const id of ['host', ids[1]]) party.send(id, 'prepared', { on: true })
    const lost = reverse ? [...ids].reverse() : ids
    for (const id of lost) party.room.disconnect(id, party.now, party.now - 60_000)
    party.room.tick(party.now)
    assert.equal(party.state.check, true)
  }
})

test('with the controls reserved for the host, others can still report how they are doing', () => {
  const { party, ids } = watching(1, { control: 'host' })
  for (const [type, fields] of [
    ['pause', { media: 1 }],
    ['seek', { media: 1, position: 5 }],
    ['rate', { media: 1, rate: 2 }],
    ['media', { after: 1, info: 'x' }],
    ['kick', { id: 'host' }],
    ['room', { control: 'everyone' }],
    ['end', {}],
  ]) {
    party.send(ids[0], type, fields)
  }
  assert.deepEqual(party.errors(ids[0]), Array(7).fill('forbidden'))
  assert.equal(party.state.phase, 'playing')
  party.send(ids[0], 'status', { hold: party.state.hold, player: 'loading' })
  assert.equal(party.state.phase, 'waiting')
})

test('with the door on "ask", the host decides', () => {
  const party = new Party({ door: 'ask' })
  const guest = party.join('guest', { card: 'hi' })
  assert.deepEqual(party.last('host', 'knock'), { type: 'knock', id: guest, card: 'hi' })
  assert.equal(party.last(guest, 'welcome'), undefined)
  assert.equal(party.last(guest, 'state'), undefined, 'the room stays private until they are let in')
  party.send(guest, 'say', { body: 'let-me-in' })
  assert.equal(party.last('host', 'say'), undefined)
  party.send('host', 'admit', { id: guest })
  assert.ok(party.last(guest, 'welcome'))
  assert.equal(party.state.people.length, 2)

  const other = party.join('other')
  party.send('host', 'deny', { id: other })
  assert.equal(party.gone.get(other), 'denied')
  const patient = party.join('patient')
  party.wait(WAIT.knock)
  assert.equal(party.gone.get(patient), 'expired')

  const last = party.join('last')
  party.send('host', 'room', { door: 'closed' })
  assert.equal(party.gone.get(last), 'closed')
  assert.equal(party.gone.get(party.join()), 'closed')
})

test('opening the door lets in those who were waiting', () => {
  const party = new Party({ door: 'ask' })
  const friend = party.join()
  party.send('host', 'room', { door: 'link' })
  assert.ok(party.last(friend, 'welcome'))
  assert.equal(party.last('host', 'knock-over').id, friend)
})

test('a crowd at the door does not keep out the ones coming back', () => {
  const { party, ids } = watching(1)
  party.send('host', 'room', { door: 'ask' })
  for (let i = 0; i < MAX_GUESTS; i++) party.join()
  assert.equal(party.gone.get(party.join('ninth')), 'full')
  for (const id of [ids[0], 'host']) {
    const { token } = party.last(id, 'welcome')
    party.drop(id)
    assert.equal(party.back(id, token), true)
  }
  // The host starts from an empty list, so they hear about everybody again, after the state.
  assert.equal(party.inbox.get('host').filter((m) => m.type === 'knock').length, MAX_GUESTS)
  assert.equal(party.inbox.get('host').at(-1).type, 'knock')
})

test('someone kicked cannot come back with the same link or place', () => {
  const { party, ids } = watching()
  const { token } = party.last(ids[0], 'welcome')
  party.send('host', 'kick', { id: ids[0] })
  assert.equal(party.gone.get(ids[0]), 'kicked')
  assert.equal(party.back(ids[0], token), false)
  const again = party.join()
  assert.equal(party.last(again, 'welcome'), undefined)
  assert.ok(party.last(again, 'knocking'))
})

test('a dropped connection gets its place back and does not stop the room', () => {
  const { party, ids } = watching()
  const { token } = party.last(ids[0], 'welcome')
  party.drop(ids[0])
  party.wait(3000)
  assert.equal(party.state.phase, 'playing')
  assert.equal(party.state.people.find((p) => p.id === ids[0]).here, false)
  assert.equal(party.back(ids[0], 'x'.repeat(43)), false)
  assert.equal(party.back(ids[0], token), true)
  assert.equal(party.state.phase, 'playing')
  assert.equal(party.last(ids[0], 'welcome').state.position, party.state.position)
  assert.equal(party.state.people.length, 3)
})

test('the place of someone who does not come back is freed', () => {
  const { party, ids } = watching()
  const { token } = party.last(ids[0], 'welcome')
  party.drop(ids[0])
  party.wait(WAIT.seat)
  assert.equal(party.state.people.length, 2)
  assert.equal(party.back(ids[0], token), false)
})

test('the room survives its host', () => {
  const { party, ids } = watching()
  const { token } = party.last('host', 'welcome')
  party.drop('host')
  party.wait(WAIT.gone - 1)
  assert.equal(party.state.host, 'host')
  party.wait(1)
  assert.equal(party.state.host, ids[0])
  assert.equal(party.state.phase, 'playing')
  party.back('host', token)
  assert.equal(party.state.host, ids[0], 'coming back does not take the room from the new host')
  party.send(ids[0], 'leave')
  assert.notEqual(party.state.host, ids[0])
})

test('a new host sees who is waiting at the door', () => {
  const { party, ids } = watching(1)
  party.send('host', 'room', { door: 'ask' })
  const friend = party.join('friend')
  party.send('host', 'leave')
  assert.equal(party.last(ids[0], 'knock').id, friend)
  party.send(ids[0], 'admit', { id: friend })
  assert.ok(party.last(friend, 'welcome'))
})

test('if everybody drops at once, the episode waits where they left it', () => {
  const { party, ids } = watching(1)
  const { token } = party.last(ids[0], 'welcome')
  party.drop('host')
  party.wait(1000)
  party.drop(ids[0])
  party.wait(60_000)
  assert.equal(party.state.phase, 'paused')
  assert.equal(party.position, 11_000)
  assert.equal(party.back(ids[0], token), true)
  assert.equal(party.state.host, ids[0])
  assert.equal(party.position, 11_000)
})

test('an empty room ends, and so does one that has lasted a day', () => {
  const { party } = watching()
  for (const id of ['host', 'guest1', 'guest2']) party.drop(id)
  party.wait(WAIT.seat)
  assert.equal(party.room.over, true)

  const long = new Party()
  long.wait(WAIT.room)
  assert.equal(long.gone.get('host'), 'expired')
  assert.equal(long.room.over, true)
})

test('a full room frees the place of someone who dropped, never of someone present', () => {
  const party = new Party()
  const ids = Array.from({ length: MAX_PEOPLE - 1 }, () => party.join())
  assert.equal(party.gone.get(party.join()), 'full')
  party.drop(ids[3])
  assert.ok(party.last(party.join(), 'welcome'))
  assert.equal(party.state.people.length, MAX_PEOPLE)
  assert.ok(!party.state.people.some((p) => p.id === ids[3]))
})

test('messages reach everybody, including who wrote them', () => {
  const { party, ids } = watching()
  party.send(ids[0], 'say', { body: 'sealed' })
  for (const id of ['host', ...ids]) {
    assert.deepEqual(party.last(id, 'say'), { type: 'say', from: ids[0], body: 'sealed' })
  }
})

test('the lock that a client works out opens with its proof', () => {
  // From the example in PROTOCOL.md.
  const { room } = new Party({ lock: 'LKtoe-2dG4hTE49BBooER6KuyPlXjT1xRqDEIzMYoo8' })
  assert.equal(room.opens('vdSBhN5q8dt8LpPzuNYi05Dq1Hj0F0NLOfWMYf6bywY'), true)
  assert.equal(room.opens('LKtoe-2dG4hTE49BBooER6KuyPlXjT1xRqDEIzMYoo8'), false)
})

test('nothing secret is shared', () => {
  const { party, ids } = watching()
  const { token } = party.last(ids[0], 'welcome')
  const seen = JSON.stringify(party.inbox.get('host'))
  assert.ok(!seen.includes(token))
  for (const person of party.room.saved.people) assert.ok(!seen.includes(person.key))
  assert.ok(!seen.includes(party.room.saved.lock))
  assert.ok(!JSON.stringify(party.room.saved).includes(token), 'the token itself is not stored')
})

// Whatever people do and in whatever order, some things must always hold.
test('random parties never break the room', () => {
  for (let seed = 1; seed <= 400; seed++) {
    const random = generator(seed)
    const pick = (list) => list[Math.floor(random() * list.length)]
    const { party } = watching(2, { control: pick(['everyone', 'host']), door: pick(['ask', 'link']) })
    const tokens = new Map()
    const dropped = new Set()
    for (let step = 0; step < 150 && !party.room.over; step++) {
      const here = [...party.room.live.keys()]
      for (const id of here) tokens.set(id, party.last(id, 'welcome')?.token ?? tokens.get(id))
      const before = {
        phase: party.state.phase,
        position: party.position,
        n: party.state.last?.n,
        now: party.now,
      }
      const id = pick(here)
      const media = (party.state.media?.n ?? 0) - (random() < 0.1 ? 1 : 0)
      const act = random()
      if (act < 0.2) party.wait(random() * pick([200, 3000, 40_000]))
      else if (act < 0.25) party.join()
      else if (act < 0.3 && dropped.size) {
        const who = pick([...dropped])
        dropped.delete(who)
        party.back(who, tokens.get(who))
      } else if (!id) party.wait(10_000)
      else if (act < 0.35) {
        dropped.add(id)
        party.drop(id)
      } else if (act < 0.65) {
        const hold = Math.max(0, party.state.hold - (random() < 0.2 ? 1 : 0))
        party.send(id, 'status', { hold, player: pick(['ready', 'ready', 'ready', 'loading', 'away']) })
      } else {
        const other = pick([...here, ...party.room.guests.keys()])
        const [type, fields] = pick([
          ['play', { media }],
          ['play', { media, in: 3000 }],
          ['play', { media, force: true }],
          ['pause', { media, position: party.position + random() * 5000 }],
          ['seek', { media, position: random() * 1_400_000 }],
          ['rate', { media, rate: pick([0.5, 1, 1.25, 2]) }],
          ['media', { after: media, info: 'next', play: random() < 0.7 }],
          ['check', { on: random() < 0.6 }],
          ['prepared', { on: random() < 0.8 }],
          ['say', { body: 'hey' }],
          ['admit', { id: other }],
          ['deny', { id: other }],
          ['host', { id: other }],
          ['room', { door: pick(['ask', 'link', 'closed']), control: pick(['everyone', 'host']) }],
          ...(random() < 0.2
            ? [
                ['kick', { id: other }],
                ['leave', {}],
              ]
            : []),
        ])
        party.send(id, type, fields)
      }
      check(party, before, `seed ${seed}, step ${step}`)
      if (random() < 0.1) sleepAndWake(party)
    }
  }
})

function check(party, before, where) {
  const { room, state } = party
  if (room.over) return
  assert.ok(Number.isFinite(party.position) && party.position >= 0, where)
  assert.ok(state.people.length >= 1 && state.people.length <= MAX_PEOPLE, where)
  assert.ok(
    state.people.some((p) => p.id === state.host),
    `the host is in the room: ${where}`,
  )
  assert.equal(new Set(state.people.map((p) => p.id)).size, state.people.length, where)
  assert.ok(room.deadline(party.now) > party.now, where)
  assert.equal(state.phase === 'idle', state.media === null, where)
  if (state.phase === 'waiting') {
    const ready = [...room.live.values()].some((l) => l.player === 'ready' && l.hold === state.hold)
    const dropped = state.people.some((p) => !p.here)
    assert.ok(state.waitingFor.length || dropped, `waits for somebody: ${where}`)
    if (ready) assert.ok(room.saved.until > party.now, where)
    assert.ok(room.saved.until <= party.now + WAIT.media, where)
    assert.equal(state.check, false, where)
  }
  if (state.phase === 'playing') {
    assert.ok(state.at - party.now <= 10_000, where)
    const present = state.people.some((p) => (p.here ? p.player !== 'away' : true))
    assert.ok(present, `somebody watches: ${where}`)
  }
  // The position only jumps when an action explains it, or when a room with nobody at the player goes back to
  // where it was left.
  const watched = state.people.some((p) => p.player !== 'away')
  if (before.n === state.last?.n && watched) {
    const elapsed = (party.now - before.now) * state.rate
    const detail = `${where}: ${JSON.stringify({ before, now: party.now, position: party.position, state })}`
    assert.ok(
      party.position >= before.position - 1 && party.position <= before.position + elapsed + 1,
      detail,
    )
  }
  // So does the disk. Only who dropped or fell behind can take a moment to get there.
  const stored = (text) =>
    JSON.parse(text, (key, value) =>
      pending(party) && ['goneAt', 'watchedAt', 'skipUntil', 'stalledAt'].includes(key) ? 0 : value,
    )
  assert.deepEqual(stored(party.stored), stored(JSON.stringify(room.saved)), where)
  // Everybody connected has the current state. Only how each one is doing can be a moment behind.
  const settled = ({ people, ...rest }) => ({
    ...rest,
    waitingFor: 0,
    people: pending(party) ? people.map(({ id, card }) => ({ id, card })) : people,
  })
  for (const id of room.live.keys()) {
    const known = party.inbox.get(id).findLast((m) => m.type === 'state' || m.type === 'welcome').state
    assert.deepEqual(settled(known), settled(state), where)
  }
}

/** Something is about to be told and stored. */
const pending = ({ room }) => room.tellAt !== Infinity

/** What happens when Cloudflare puts the room to sleep: only what was stored comes back. It never does with a timer on. */
function sleepAndWake(party) {
  if (party.room.over || pending(party)) return
  const { saved, live, guests } = JSON.parse(
    JSON.stringify({
      saved: party.room.saved,
      live: [...party.room.live],
      guests: [...party.room.guests.values()],
    }),
  )
  const before = party.state
  party.room = Room.load(saved, live, guests, party.out, party.now)
  assert.deepEqual(party.state, before)
}

function generator(seed) {
  let a = seed
  return () => {
    a = (a + 0x6d2b79f5) | 0
    let t = Math.imul(a ^ (a >>> 15), 1 | a)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}
