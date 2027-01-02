# Candyplay room server

[Español](README.es.md)

A small server that lets several people watch an episode at the same time, each with their own copy. It coordinates the
position and passes messages along. The video never goes through it. It runs on a computer of your own with Node.js, or
on Cloudflare Workers with one Durable Object per room. Both follow the same rules.

Candyplay's rooms use it. It also has the page that opens when someone follows an invitation link.

## Try it on your computer

You need Node.js 24 or later.

```sh
cd server
npm ci
npm test
npm start
```

The tests run both versions. The Cloudflare one uses its engine locally, so it needs no account and publishes nothing.

## On your own server

Any Linux machine that is always on will do, even if it already runs something else. With 2,000 people in 500 rooms,
the server used 110 MB of memory and 1.5% of one core, and sent less than 1 Mbit/s. We measured that on a Windows PC,
without the proxy.

You need a domain or subdomain that points to the machine, and ports 80 and 443 open. Some providers have two
firewalls, theirs and the system's. On Oracle Cloud, open the ports in the network's security list and also in the
machine. Oracle warns against using UFW for this on Ubuntu, because the machine might not start again.

1. Download the repository to `/opt/candyplay` and install the only dependency:

   ```sh
   sudo git clone --depth 1 https://github.com/Saicooh/candyplay /opt/candyplay
   cd /opt/candyplay/server
   sudo npm ci --omit=dev
   ```

2. Start it with the system. [`candyplay-rooms.service`](candyplay-rooms.service) limits its memory to 400 MB and gives
   way to whatever else the machine runs:

   ```sh
   sudo cp candyplay-rooms.service /etc/systemd/system/
   sudo systemctl enable --now candyplay-rooms
   ```

3. Put a proxy with TLS in front. With [Caddy](https://caddyserver.com), which gets the certificate by itself, this is the
   whole `Caddyfile`:

   ```
   rooms.example.com {
     reverse_proxy 127.0.0.1:8787
   }
   ```

Open `https://rooms.example.com/health` to check that it answers, and `https://rooms.example.com/r/` to see the invitation
page.

Share the code with **Copy code** so others can join without changing their settings. It ends in `@` and your server's
address. If someone types only the letters, Candyplay uses the server they have selected.

### Update it

```sh
cd /opt/candyplay
sudo git fetch --depth 1 origin main
sudo git reset --hard FETCH_HEAD
cd server
sudo npm ci --omit=dev
sudo cp candyplay-rooms.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl restart candyplay-rooms
```

The rooms are kept, and the connection drops for a moment. The proxy needs no changes. Whatever you changed in
`/opt/candyplay` is lost, so keep your settings apart, as explained below.

### Settings

Run `sudo systemctl edit candyplay-rooms`, write `[Service]` and below it one line for each setting, such as
`Environment=MAX_ROOMS=100`. Then restart it with `sudo systemctl restart candyplay-rooms`.

| Variable          | Default     | Use                                                                    |
| ----------------- | ----------- | ---------------------------------------------------------------------- |
| `HOST`            | `127.0.0.1` | Address where it listens. Leave it if the proxy is on the same machine |
| `PORT`            | `8787`      | Port                                                                   |
| `DATA`            | `data`      | Folder with one file per room                                          |
| `MAX_ROOMS`       | `500`       | Rooms at once                                                          |
| `MAX_CONNECTIONS` | `2000`      | People connected at once                                               |

The proxy has to send `X-Forwarded-For`, as Caddy does. Without it, the limits per network treat everybody as one person.

## On Cloudflare

The free plan is enough. The first time, Cloudflare asks you to choose a name for your `workers.dev` address.

```sh
npx wrangler login
npm run deploy
```

The command shows the server's address. Open `/health` there to check that it answers. Rooms are kept when you publish a
new version. Someone may be disconnected for a moment, and can go back to their place.

To remove the server with all its rooms, use `npx wrangler delete`.

Cloudflare allows 100,000 requests and 100,000 written rows a day. We simulated three hours with four people, and that
is enough for **between 200 and 300 rooms like that a day**, depending on how much they pause and how long their files
take to load. We haven't measured it on a real account.

That figure counts 20 messages as one request, as Cloudflare's pricing page says. If that didn't apply to the free
plan, there would be room for about 30.

Past the limit, rooms stop working until 00:00 UTC. Nothing is charged. Anyone who knows the server's address can use
up the day's allowance on purpose, and nothing here prevents it.

## Privacy

- Candyplay encrypts names, photos, titles and messages with a key that comes from the invitation, and the server passes them on
  without having it. The secret is short so that it can be typed, and whoever runs the server could find it out with a
  great deal of computing. The invitation page comes from the server too, so a modified one could read the secret there.
  Pasting the link in Candyplay avoids that page. [How much it protects](PROTOCOL.md#what-that-is-worth).
- Until the room ends, the server keeps positions, times, settings and the shared queue. Names and titles are
  encrypted, including those in the queue. Others in the room can see which queued episodes you have available.
  Candyplay encrypts this information and the server discards it when you disconnect or the queue changes. Messages
  are passed on without being stored. Cloudflare keeps a recovery history of up to 30 days, from which the server's owner
  might be able to restore a room.
- It doesn't store addresses or request logs. On your own server, addresses stay in memory while someone is connected
  and about two minutes more, for the limits per network. Check what your proxy logs. Cloudflare sees the addresses, and
  its limit uses them for a minute.

[The protocol](PROTOCOL.md) explains the messages and the limits.
