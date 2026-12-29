import { existsSync, readFileSync } from 'node:fs'
import { defineConfig, type Connect } from 'vite'
import { svelte } from '@sveltejs/vite-plugin-svelte'

// The browser preview has no Tauri commands. Keep the app ID on the local server.
function rankingPreview({ middlewares }: { middlewares: Connect.Server }) {
  const config = '.cargo/config.toml'
  const id =
    process.env.CANDYPLAY_MAL_CLIENT_ID?.trim() ||
    (existsSync(config) &&
      readFileSync(config, 'utf8').match(
        /^\s*CANDYPLAY_MAL_CLIENT_ID\s*=\s*["']([a-z0-9]{32})["']/im,
      )?.[1])
  middlewares.use('/api/mal/ranking', async (req, res) => {
    const route = req.url?.match(/^\/(all|tv|movie|ova|special)\/([1-9]\d{0,3}|10000)$/)
    if (!route || req.method !== 'GET') return res.writeHead(404).end()
    if (!id || !/^[a-z0-9]{32}$/i.test(id)) return res.writeHead(403).end()
    const query = new URLSearchParams({
      ranking_type: route[1],
      offset: String((Number(route[2]) - 1) * 30),
      limit: '30',
      nsfw: 'false',
      fields:
        'mean,media_type,status,start_date,num_episodes,alternative_titles,nsfw,rating,genres,synopsis',
    })
    try {
      const result = await fetch('https://api.myanimelist.net/v2/anime/ranking?' + query, {
        headers: { 'X-MAL-CLIENT-ID': id },
        redirect: 'error',
        signal: AbortSignal.timeout(15000),
      })
      if (!result.ok) return res.writeHead(result.status).end()
      const body = await result.text()
      res.writeHead(200, { 'Content-Type': 'application/json' }).end(body)
    } catch {
      res.writeHead(502).end()
    }
  })
}
export default defineConfig({
  plugins: [
    svelte(),
    { name: 'mal-ranking', configureServer: rankingPreview, configurePreviewServer: rankingPreview },
  ],
  server: {
    host: '127.0.0.1',
    port: 1420,
    strictPort: true,
    // Keep Vite's default exclusions and protect the local Cargo environment too.
    fs: {
      deny: [
        '.env',
        '.env.*',
        '*.{crt,pem,key,p12,pfx,cer,der}',
        '.npmrc',
        '.yarnrc.yml',
        '**/.git/**',
        '**/.cargo/**',
      ],
    },
  },
  build: { target: 'es2022' },
})
