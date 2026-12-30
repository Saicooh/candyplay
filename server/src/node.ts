/** Starts the rooms on a computer of your own. README.md explains the variables. */
import { RoomServer } from './rooms.ts'

const { HOST = '127.0.0.1', PORT = '8787', DATA = 'data', MAX_ROOMS, MAX_CONNECTIONS } = process.env
const server = new RoomServer({
  host: HOST,
  port: Number(PORT),
  data: DATA,
  maxRooms: Number(MAX_ROOMS ?? 500),
  maxConnections: Number(MAX_CONNECTIONS ?? 2000),
})
const { port, recovered } = await server.listen()
console.log(`Listening on http://${HOST}:${port}. Rooms recovered: ${recovered}.`)
for (const signal of ['SIGINT', 'SIGTERM'] as const)
  process.once(signal, () => server.stop().then(() => process.exit()))
