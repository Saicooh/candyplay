# Room protocol, version 1

How a client talks to the room server. The types are in [`src/protocol.ts`](src/protocol.ts), and the rules in
[`src/room.ts`](src/room.ts).

Everybody plays their own copy of the episode. The room owns the clock: it says what is playing, at which
position and since when, and each client makes its player match. No player is the reference, not even the host's.

## Connecting

| Address                      | Use                                                      |
| ---------------------------- | -------------------------------------------------------- |
| `GET /health`                | `{"ok":true,"protocol":1}`                               |
| WebSocket `/v1/rooms`        | Create a room. The first message is `create`.            |
| WebSocket `/v1/rooms/<code>` | Enter or go back. The first message is `enter`/`resume`. |

Codes have 8 characters from `ABCDEFGHJKMNPQRSTUVWXYZ23456789`. Send them in capitals.

A rejected handshake has a JSON body with `error`:

| Status | `error`           | Meaning                                                |
| ------ | ----------------- | ------------------------------------------------------ |
| 403    | `browser`         | The request has an `Origin`. Web pages can't use this. |
| 404    | `no-room`         | That room doesn't exist or has ended.                  |
| 409    | `full`            | Too many people are connecting at once. Try again.     |
| 409    | `taken`           | No free code was found. Try again.                     |
| 426    | `not-a-websocket` |                                                        |
| 429    | `slow-down`       | Too many attempts or connections from this network.    |
| 503    | `busy`            | The server is full. Try again later.                   |

Any other status, or a body that isn't JSON, comes from whatever is in front of the server, which isn't answering. Try
again later.

Every message is a JSON text with a `type`. Yours can have up to 8192 characters. The server's can reach about 13,500
in a full room. The first one has to arrive within 10 seconds and carries the protocol version in `v`.

Send the text `ping` every 20 seconds, whatever else you send. The server answers `pong`. After 50 seconds without a
`ping` it closes the connection. On Cloudflare that can wait until something happens in the room, up to 10 minutes.

When the server lets go of a connection, it sends `bye` with a `reason` and closes with code 4000. Close your side
too. Reconnect by yourself only if an open connection drops without a `bye`, or after `silent` or `too-fast`, waiting
longer each time, up to about 15 seconds. After any other reason, or a 404, stop and tell the person.

If more than 50 seconds have passed since your last `ping`, for example because the computer was asleep, don't send
another: close, and go back with `resume`. That way the room knows when you stopped watching.

## Entering

`create` starts the room and makes that person its host:

```json
{
  "type": "create",
  "v": 1,
  "lock": "<43 characters>",
  "card": "<sealed>",
  "door": "ask",
  "control": "everyone"
}
```

The invitation link carries a secret `proof` of 32 random bytes in base64url. `lock` is the SHA-256 of that text,
also in base64url, so the server can check a proof without knowing it beforehand.

`door` decides who gets in:

- `ask` (default): the host accepts each person.
- `link`: whoever sends the right `proof` enters. The others have to ask.
- `closed`: nobody else.

A guest sends `enter` with any of `proof`, `card` and `hello`. They receive `welcome` if they are in, or `knocking`
while the host decides. The host receives `knock`, with the guest's `card` and `hello` if they sent them, and `linked`
telling whether the proof was right. They answer `admit` or `deny`. The card is what the guest says about themselves:
it proves nothing.

`knock-over` tells the host that someone is no longer waiting, for whatever reason. Knocks expire after 2 minutes.
A new host, or one who comes back, receives the pending ones again after the `state`, so start then from an empty list.
Changing the door to `link` lets in those who were waiting with the link.

At the door there is no token yet: to give up, close the connection, and if it drops, send `enter` again.

`hello` and the `reply` in `admit` let the two exchange a key when the guest only has the code.
[What the server can't read](#what-the-server-cant-read) explains what that is worth.

`welcome` has the room's `code`, the person's `id`, a private `token`, the server's time in `now`, the whole `state` and, if
the host sent one, the `reply`.

### Coming back

If the connection drops, connect to the same code and send `resume` with `id` and `token`. The place is kept for 5
minutes, unless the room is full: then a new person takes the place of whoever dropped first. If the old
connection still looked open, it gets `bye` with `replaced`.

The server keeps the place, not the status. After every `welcome`, send `status` again even if nothing has changed for
you, also if you are `away`, and `prepared` if the waiting room is open. Until then, after a `resume`, you count as
`loading` and the next start waits for you. Commands from before the drop must not be sent again: look at the `state` first.

If the server stopped suddenly, the room can come back one step behind. `hold` and `n` may then be lower than the ones you
had, so check whether they are different, not whether they are higher.

After 20 seconds without the host, whoever has been in the room longest becomes the host, preferably someone with
the episode open. `kick` also changes `link` to `ask`, because that person still has the link. Going back to `link` lets
them in again.

## State

The server sends the whole `state` every time something changes, so a client never has to combine messages.

| Field                     | Meaning                                                                                     |
| ------------------------- | ------------------------------------------------------------------------------------------- |
| `media`                   | `{ n, info }`. `n` grows with each episode; `info` is sealed. Null before the first one.    |
| `phase`                   | `idle`, `paused`, `waiting` (somebody is loading) or `playing`                              |
| `position`                | Milliseconds, at the server time `at`                                                       |
| `rate`                    | Speed, from 0.5 to 2                                                                        |
| `hold`                    | Grows every time the room stops at a new point                                              |
| `waitingFor`              | Who the room is waiting for                                                                 |
| `last`                    | `{ n, kind, by, from }`: who did the last thing. `by` is null if the room did it by itself. |
| `check`                   | The waiting room is open: see below                                                         |
| `host`, `control`, `door` | The host's `id`, and the room's two settings                                                |
| `people`                  | `id`, `card` (sealed), `here`, `player`, `match`, `prepared`, in order of arrival           |

While `phase` is `playing`, the position at server time `t` is `position + max(0, t - at) * rate`. `at` is usually a
little in the future, so that everybody starts at the same instant: stay paused at `position` until then. In the
other phases, stay paused at `position`. The server doesn't know how long the episode is, so clients stop at the
end by themselves.

### Staying in step

These numbers are a starting point that worked in simulations, not part of the contract. Compare your player with the room
every second or so. Up to 40 ms, leave it alone. Beyond that, play up to 5% faster or slower until it matches. Beyond a second,
jump to where the room will be when the jump ends, going by how long your last one took. Don't report it: the others
don't have to stop because one player catches up.

At the end of your copy, or if the room is beyond it, stay on the last frame and say `ready`.

### The server's clock

Send `clock` with your own time in `t0`. The server returns it with its time in `t1`. With the time of arrival `t2`,
the round trip is `t2 - t0` and the difference between clocks is about `t1 - (t0 + t2) / 2`. Take `t0` and `t2` from a
clock that never jumps, not from the time of day.

Ask 5 times after entering, then once a minute, and always use the answer with the shortest round trip of the last 5.
Send that round trip as `rtt` in the next `clock`: the server uses the slowest one to choose how early to announce each
start.

## Loading together

Report the player with `status`, copying `hold` from the state it responds to:

- `ready`: paused at `position` with the image decoded, or playing.
- `loading`: opening the file, or stopped because data is missing. Not for a seek.
- `away`: the episode isn't open. The room never waits for these people.

After a new `hold`, send only `ready` once you are there. Until then you already count as missing.

`match` says whether this copy is the `same`, `different` or `missing`. It is only information for the others.
Send it with every `status`: leaving it out clears it.

In `waiting`, the room starts when everybody at the player is `ready` for the current `hold`. After 15 seconds
(30 with a new episode) it goes on without those who are missing, and doesn't wait for them again for a minute.
It never starts for nobody: if no one is ready by then, it starts with the first who is. `play` with `force` lets the
host skip the rest of the wait.

Going from `ready` to `loading` while the room plays stops it for everybody at that point. If the same person does it
again within a minute and somebody else is ready, the room goes on without waiting for them for another minute, and they have to catch up.
Someone who joins a room that is already playing doesn't stop it.

A new `media` puts everybody in `loading`, even those who were `away`. If you aren't going to open it, say `away`.

When nobody is left at the player, the room pauses where the last person left it.

## Commands

| Message                                   | Effect                                                                                                       |
| ----------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| `play { media, in?, force? }`             | Start when everybody is ready. `in` adds a countdown, up to 10 s. Without it, during a countdown, start now. |
| `pause { media, position? }`              | Pause. `position` is what this person saw, kept if within 2 s.                                               |
| `seek { media, position }`                | Go to that point and wait for everybody, or stay paused.                                                     |
| `rate { media, rate }`                    | Change the speed.                                                                                            |
| `media { after, info, position?, play? }` | Change the episode.                                                                                          |
| `say { body }`                            | Send a sealed message or reaction. It also comes back to its author.                                         |
| `card { body }`                           | Change your sealed name and picture.                                                                         |
| `prepared { on }`                         | Say that you're prepared, in the waiting room.                                                               |
| `leave`                                   | Go out and give up the place. The room ends when no places are left.                                         |
| `check { on }`                            | Host. Open or close the waiting room.                                                                        |
| `admit { id, reply? }`, `deny { id }`     | Host. Answer a knock.                                                                                        |
| `kick { id }`, `host { id }`              | Host. Remove someone or give them the room.                                                                  |
| `room { control?, door? }`                | Host. Change who controls and who gets in.                                                                   |
| `end`                                     | Host. End the room for everybody.                                                                            |

`play`, `pause`, `seek`, `rate` and `media` are for everybody, or only for the host if `control` is `host`.

`media` in a command is the `n` that the person was seeing. If the episode has changed, the command is dropped with
`stale`. `after` in `media` works the same way (0 for the first one), so two "next" that cross on the way move one episode,
not two. When a new `media` from someone else arrives, ignore your person's "next" for 2 seconds: they were
probably reacting to the same credits.

While someone drags the seek bar, send only the final point. Each `seek` makes everybody load again, and undoing it
goes back to where the last one started.

With `check`, the room stays paused while people arrive. When everybody is `prepared`, there are at least two, and somebody
has the episode open, it starts with a 3-second countdown. Someone who has just dropped has 20 seconds to come back
before the rest go on. The host's `play` starts it earlier.

A rejected command gets `error` with a `code` and the `type` it answers in `re`: `invalid`, `stale`, `forbidden`,
`idle` (there is no episode yet), `checking` (only the host can start now), `slow-down` or `unknown-person`.

## What the server can't read

`card`, `info`, `body`, `hello` and `reply` have to be encrypted by the client and encoded in base64url. The server
rejects any other character. That catches most text sent by mistake, but not a single word such as a name, so
test the client's encryption separately. The server does see the code, positions, times, how many people there are, and
their network addresses while they are connected.

The key travels in the part of the invitation link after `#`, never to the server. How it is derived and used
belongs to the client, and isn't defined yet. Two things are certain:

- The server receives `proof`, so the key can't be derived from it.
- Someone who enters with only the code gets the key through the server. A modified server could swap the
  keys of both sides without either noticing, unless they compare a short number taken from both.

## Limits

| What                    | Limit                                                                                                   |
| ----------------------- | ------------------------------------------------------------------------------------------------------- |
| People in a room        | 16, counting the places of those who dropped                                                            |
| People at the door      | 8 with the link and 8 without it. The next one gets `bye` with `full`                                   |
| Life of a room          | 24 hours, or 5 minutes after the last person drops, up to 15 if the connection was lost without closing |
| Messages per connection | 40 at once and 10 a second. Beyond that, `too-fast`                                                     |
| `say` per connection    | 6 at once and 1 a second. The rest get `slow-down`                                                      |
| `info`, `body`          | 2048 characters                                                                                         |
| `hello`, `reply`        | 1024 characters                                                                                         |
| `card`                  | 512 characters                                                                                          |
