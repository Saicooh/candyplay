# Room protocol, version 1

How a client talks to the room server. The types are in [`src/protocol.ts`](src/protocol.ts), and the rules in
[`src/room.ts`](src/room.ts).

Everybody plays their own copy of the episode. The room owns the clock: it says what is playing, at which
position and since when, and each client makes its player match. No player is the reference, not even the host's.

## Connecting

| Address                      | Use                                                      |
| ---------------------------- | -------------------------------------------------------- |
| `GET /health`                | `{"ok":true,"protocol":1}`                               |
| `GET /r/<code>`              | The page that an invitation link opens in a browser.     |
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

Every message is a JSON text with a `type`. Yours can have up to 8192 characters. Allow 128 KiB for a server
message in a full room with a full queue. The first message has to arrive within 10 seconds and carries
the protocol version in `v`.

Send the text `ping` every 20 seconds, whatever else you send. The server answers `pong`. After 50 seconds without a
`ping` it closes the connection. On Cloudflare that can wait until something happens in the room, up to 10 minutes.
With pause on disconnect enabled, Cloudflare also checks the viewers' connection deadlines during playback.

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

Everybody works out the same `proof` from the secret in the [invitation](#the-invitation). `lock` is its SHA-256 in
base64url, so the server can check a proof without knowing it beforehand.

`door` decides who gets in:

- `ask` (default): the host accepts each person.
- `link`: whoever has the invitation enters.
- `closed`: nobody else.

A guest sends `enter` with `proof` and an optional `card`. Without the right proof they don't have the key either and
couldn't read a thing, so they get `bye` with `no-room` and nobody in the room finds out. With it they receive
`welcome` if they are in, or `knocking` while the host decides. The host receives `knock`, with the guest's `card` if
they sent it, and answers `admit` or `deny`. The card is what the guest says about themselves: it proves nothing.

`knock-over` tells the host that someone is no longer waiting, for whatever reason. Knocks expire after 2 minutes.
A new host, or one who comes back, receives the pending ones again after the `state`, so start then from an empty list.
Changing the door to `link` lets in those who were waiting.

At the door there is no token yet: to give up, close the connection, and if it drops, send `enter` again.

`welcome` has the room's `code`, the person's `id`, a private `token`, the server's time in `now` and the whole `state`.

### Coming back

If the connection drops, connect to the same code and send `resume` with `id` and `token`. The place is kept for 5
minutes, unless the room is full: then a new person takes the place of whoever dropped first. If the old
connection still looked open, it gets `bye` with `replaced`.

The server keeps the place, not the status. After every `welcome`, send `status` again even if nothing has changed for
you, also if you are `away`, and `prepared` if the waiting room is open. Until then, after a `resume`, you count as
`loading` and the next start waits for you. Commands from before the drop must not be sent again: look at the `state` first.

If the server stopped suddenly, the room can come back one step behind. `hold` and `n` may then be lower than the ones you
had, so check whether they are different, not whether they are higher. Any stop can also forget who dropped or came back
in its last tenth of a second.

After 20 seconds without the host, whoever has been in the room longest becomes the host, preferably someone with
the episode open. `kick` also changes `link` to `ask`, because that person still has the link. Going back to `link` lets
them in again.

## State

The server sends the whole `state` every time something changes, so a client never has to combine messages. How each
person is doing (`here`, `player`, `match`, `waitingFor`, `availability`) can arrive up to 100 ms late, so that a full room hears it
once and not sixteen times. Anything else, including someone running out of data, goes out at once and takes those
changes along. After 20 of those in a row, with 5 more a second, they also wait up to 100 ms. A `status` that changes
nothing for the others isn't passed on.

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
| `host`, `control`, `door` | The host's `id`, who controls the video and who can enter                                    |
| `queue`, `revision`       | Ordered list of `{ id, info, by, card }` and its current version                              |
| `editors`                 | Who can add, move and remove entries, `everyone` or `host`                                    |
| `availability`            | Sealed reports for this queue, keyed by person ID                                            |
| `breaks`                  | `{ disconnect, close, resume, seconds }` for automatic pauses                                |
| `returning`               | Only during a pause that can resume automatically. IDs of viewers the room is waiting for    |
| `undo`                    | Action number of the last seek that can be undone, absent otherwise                          |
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

A local video offset only affects the player. Add it to the room's target position when following the room,
and subtract it from player positions when sending a seek or pause. The offset stays on the viewer's device.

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
- `away`: the episode isn't open. Ordinary loading waits skip these people.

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

### Pausing when a viewer leaves

The host can send `room` with just the fields of `breaks` that changed. Omitted fields keep their current values. Defaults are
`{"disconnect":false,"close":false,"resume":true,"seconds":60}`. Use a whole number from 5 to 300 for `seconds`.
With `disconnect`, losing a viewer's connection pauses the room, including when a new connection replaces
the old one before its timeout. With `close`, the room pauses when a viewer closes the player and sends
`away`. Only viewers who have reported `ready` for this episode count. Joining, reporting a missing file on
an episode change, explicitly leaving the room and being removed by the host don't trigger a break.

The first loss stops the clock. With `resume` enabled, the room waits for the missing viewers to report
`ready` for the paused frame. Further losses during the same pause don't restart the timer.
The usual loading checks apply when everybody returns, but the total wait is limited by `seconds`.
At timeout, ready viewers continue. If nobody is ready, playback stays paused.
Playing, explicitly pausing, opening the waiting room, choosing a new episode or disabling automatic resume
cancels the pending restart. A manual pause always stays paused until somebody presses play.

### Shared queue

Older version 1 servers omit `queue` and `breaks`. In that case, hide the shared controls and leave the
personal queue alone. Older clients still follow the current episode, even when they can't see the queue.

Start with `queue: []` and `revision: 0`. Each edit increments the revision. The room assigns each new item
a positive numeric ID that stays with it as it moves. `info` is sealed exactly as for `media`. `by` and the
sealed `card` identify who added the episode, even after they leave. Each viewer looks up the episode in
their own library. No paths, local library IDs or video files go to the server.

`editors` starts with the value of `control` when the room is created. The host can then change them
independently. `advance` requires playback permission and selects a queued episode by ID. It removes that
entry and starts loading it from zero for the group in one update. Use the current queue `revision` and
the current episode number in `after` (0 before the first episode). On `stale`, refresh from the latest
state. A direct `media` command leaves the queue intact.

When the queue is nonempty, send `available` after a welcome, a revision change or a change in local
availability. Seal `{ revision, mask }` as `body`, where `mask` is an unsigned 32-bit integer. Bit 0 means
the first entry is available, bit 1 means the second, and so on. The server discards reports on disconnect
or queue edits. Ignore reports whose sealed revision differs from the queue's. A missing report means
availability is unknown.

## Commands

| Message                                   | Effect                                                                                                             |
| ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| `play { media, in?, force? }`             | Start when everybody is ready. `in` adds a countdown, up to 10 s. Without it, during a countdown, start now.       |
| `pause { media, position? }`              | Pause. `position` is what this person saw, kept if within 2 s.                                                     |
| `seek { media, position, go? }`           | Go to that point and wait for everybody, or stay paused. With `go`, a room that is playing doesn't stop: see below |
| `undo { media, action }`                  | Return to the position just before the seek identified by `undo` in the state.                                     |
| `rate { media, rate }`                    | Change the speed.                                                                                                  |
| `media { after, info, position?, play? }` | Change the episode.                                                                                                |
| `enqueue { info }`                        | Append a sealed episode to the room's queue.                                                                       |
| `move { id, index, revision }`            | Move the entry to a new zero-based index.                                                                          |
| `remove { id, revision }`                 | Remove the entry from the queue.                                                                                   |
| `advance { id, revision, after }`         | Start a queued episode and remove that entry.                                                                      |
| `available { revision, body }`            | Report which queued episodes are available locally.                                                                |
| `say { body }`                            | Send a sealed message or reaction. It also comes back to its author.                                               |
| `card { body }`                           | Change your sealed name and picture.                                                                               |
| `prepared { on }`                         | Say that you're prepared, in the waiting room.                                                                     |
| `leave`                                   | Go out and give up the place. The room ends when no places are left.                                               |
| `check { on }`                            | Host. Open or close the waiting room.                                                                              |
| `admit { id }`, `deny { id }`             | Host. Answer a knock.                                                                                              |
| `kick { id }`, `host { id }`              | Host. Remove someone or give them the room.                                                                        |
| `room { control?, door?, editors?, breaks? }` | Host. Change playback and queue permissions, entry settings and automatic pauses.                             |
| `end`                                     | Host. End the room for everybody.                                                                                  |

`play`, `pause`, `seek`, `undo`, `rate`, `advance` and `media` are for everybody, or only for the host if `control` is `host`.

`media` in a command is the `n` that the person was seeing. If the episode has changed, the command is dropped with
`stale`. `after` in `media` works the same way (0 for the first one), so two "next" that cross on the way move one episode,
not two. When a new `media` from someone else arrives, ignore your person's "next" for 2 seconds: they were
probably reacting to the same credits.

With `go`, whoever jumps goes on playing from there and `hold` doesn't change. The others see that the room is somewhere else
while it plays, and jump to where it will be when their jump ends. Someone who can't play from there says `loading`, as
always. An older server ignores `go` and waits for everybody.

While someone drags the seek bar, send only the final point. `undo` applies once and preserves whether the
room is playing or paused. A pause, play or speed change leaves it available. A new seek replaces it, and
a new episode clears it. The server rejects an outdated `action` with `stale`.

With `check`, the room stays paused while people arrive. When everybody is `prepared`, there are at least two, and somebody
has the episode open, it starts with a 3-second countdown. Someone who has just dropped has 20 seconds to come back
before the rest go on. The host's `play` starts it earlier.

A rejected command gets `error` with a `code` and the `type` it answers in `re`: `invalid`, `stale`, `forbidden`,
`idle` (there is no episode yet), `checking` (only the host can start now), `queue-full`, `slow-down` or `unknown-person`.

## The invitation

A link `https://<server>/r/<code>#<secret>`. The secret has 8 characters from the same alphabet as the code, chosen at
random by whoever creates the room. It comes after `#`, a part that browsers never send, so opening the link doesn't
give it to the server. By hand, the two together are a code of 16 characters: `ABCD-EFGH-JKMN-PQRS`. It doesn't say
which server it is for.

The page at `/r/<code>` is the same for every room and doesn't know whether that one exists. Its script reads the
secret in the browser and opens `candyplay://join/<server>/<code>#<secret>`.

## What the server can't read

`card`, `info` and `body` are encrypted by the client with a key that comes from the secret:

1. `K` = Argon2id of the secret, with the salt `candyplay-room-1`, 64 MiB of memory, 3 passes, 1 lane and 64 bytes of output.
2. `proof` = the first 32 bytes of `K` in base64url. This is what the server receives.
3. `lock` = the SHA-256 of the text `proof`, in base64url.
4. The key is the other 32 bytes of `K`. They never leave the client, and `proof` says nothing about them.

Each text is JSON in UTF-8, padded with spaces at the end to a multiple of 64 bytes. It is sealed with
XChaCha20-Poly1305 and a random nonce of 24 bytes. The associated data is the name of the field, `card`, `info` or
`body`, so a text can't be passed off as another kind. What travels is the nonce followed by the result, in base64url.
No base64url here has `=` at the end. A `card` has room for 320 bytes of JSON, and `info` and `body` for 1472.

To check a client, with the secret `JKMNPQRS`:

```
proof  vdSBhN5q8dt8LpPzuNYi05Dq1Hj0F0NLOfWMYf6bywY
lock   LKtoe-2dG4hTE49BBooER6KuyPlXjT1xRqDEIzMYoo8
card   AAECAwQFBgcICQoLDA0ODxAREhMUFRYXJIZs0IYAT5KO2ficaA5tvLz-3VyZ-e3B2hW_LfM2Qu3z
       XZIOCQzY0iz4rWPGF7Je9GAhAzCYKEOVY1Vy75DNCEYgC3XKIoj-Pg3fRkNefto
```

That `card`, in a single line, opens as `{"name":"Ana","color":"#ff79a6"}`.

A profile photo needs nothing from the server. The card names it with `photo`, the first 8 bytes of the SHA-256 of the
file in hexadecimal, and the file travels in the `body` of several `say`:

- `{"photo":{"id","part","of","data"}}` is a piece: up to 16, each with up to 1360 characters of base64. The file is a JPEG of
  up to 16,320 bytes and 320 × 320 pixels. Ignore it unless the sender's card has that `id` and the file matches it.
- `{"want":["<id>"]}` asks for the photos that haven't arrived. The owner sends them again to everybody,
  10 seconds after the last time at the earliest.

Candyplay sends the first 3 pieces together and leaves 1.5 seconds between the rest, so they fit in the limit of `say` along with the chat.

The server rejects any character outside base64url. That catches most text sent by mistake, but not a single word such
as a name, so test the client's encryption separately.

### What that is worth

The secret has about 40 bits, few enough to type by hand. That is less than a normal key, and what makes up for it is
that each guess is slow and that a room lasts a day at most. Whoever runs the server, or copies its files, can try
secrets on their own until one matches `lock`. Each try takes 64 MiB and about 0.1 seconds on one core of a desktop
PC. Trying them all would take that core more than 2,000 years, and someone with many machines, proportionally less.
The salt is the same for every room, because the lock is sent before the room has a code, so that work would only have
to be done once for all of them. It is enough for the names and titles of an evening. It isn't for anything that has
to stay secret for years.

The page behind the link comes from the server too, so a modified server could change its script and read the secret of
whoever opens it in a browser. Someone who pastes the link or types the code in Candyplay doesn't go through that page.

Even without the key, the server sees:

- Each person's network address while they are connected, and when they come and go.
- Positions, speed, pauses, queue order, who does each thing and the settings of the room.
- When each text is sent, and its size, rounded to 64 bytes.

It can't write or change a text, but it could drop one, repeat it, or say that it came from someone else in the same
room. Everybody with the invitation has the same key, also someone who was removed: for a room without them, create
another one.

## Limits

| What                    | Limit                                                                                                   |
| ----------------------- | ------------------------------------------------------------------------------------------------------- |
| People in a room        | 16, counting the places of those who dropped                                                            |
| People at the door      | 8. The next one gets `bye` with `full`                                                                  |
| Life of a room          | 24 hours, or 5 minutes after the last person drops, up to 15 if the connection was lost without closing |
| Messages per connection | 40 at once and 10 a second, counting ping and pong frames. Beyond that, `too-fast`                      |
| Pieces of a message     | 16 frames. Send each message whole                                                                      |
| Waiting to be read      | 256 KB or 200 messages for each person. Beyond that, the connection is cut                              |
| `say` per connection    | 6 at once and 1 a second. The rest get `slow-down`                                                      |
| Shared queue            | 32 entries                                                                                              |
| `info`, `say.body`      | 2048 characters                                                                                         |
| `card`, `available.body` | 512 characters                                                                                          |
