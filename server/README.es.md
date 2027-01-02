# Servidor de salas de Candyplay

[English](README.md)

Un servidor pequeño para que varias personas vean un episodio a la vez, cada una con su copia. Coordina la posición y
reparte los mensajes. El vídeo no pasa por él. Funciona en una máquina tuya con Node.js, o en Cloudflare Workers con un
Durable Object por sala. Los dos siguen las mismas reglas.

Lo usan las salas de Candyplay. También tiene la página que se abre al seguir un enlace de invitación.

## Probarlo en tu ordenador

Necesitas Node.js 24 o posterior.

```sh
cd server
npm ci
npm test
npm start
```

Las pruebas ejecutan las dos versiones. La de Cloudflare usa su motor en local, así que no necesita cuenta ni publica
nada.

## En tu propia máquina

Sirve cualquier máquina con Linux que esté siempre encendida, aunque ya tenga otra cosa funcionando. Con 2.000 personas
en 500 salas, el servidor usó 110 MB de memoria y un 1,5 % de un núcleo, y envió menos de 1 Mbit/s. Lo medimos en un PC
con Windows, sin el proxy.

Necesitas un dominio o subdominio que apunte a la máquina, y los puertos 80 y 443 abiertos. Algunos proveedores tienen
dos cortafuegos, el suyo y el del sistema. En Oracle Cloud, abre los puertos en la lista de seguridad de la red y
también en la máquina. Oracle avisa de que no uses UFW para esto en Ubuntu, porque la máquina podría no volver a arrancar.

1. Descarga el repositorio en `/opt/candyplay` e instala la única dependencia:

   ```sh
   sudo git clone --depth 1 https://github.com/Saicooh/candyplay /opt/candyplay
   cd /opt/candyplay/server
   sudo npm ci --omit=dev
   ```

2. Haz que arranque con el sistema. [`candyplay-rooms.service`](candyplay-rooms.service) limita su memoria a 400 MB y
   cede el paso a lo demás que haya en la máquina:

   ```sh
   sudo cp candyplay-rooms.service /etc/systemd/system/
   sudo systemctl enable --now candyplay-rooms
   ```

3. Pon delante un proxy con TLS. Con [Caddy](https://caddyserver.com), que consigue el certificado él solo, este es el
   `Caddyfile` entero:

   ```
   salas.example.com {
     reverse_proxy 127.0.0.1:8787
   }
   ```

Abre `https://salas.example.com/health` para comprobar que responde, y `https://salas.example.com/r/` para ver la página de
invitación.

Comparte el código con **Copiar código** para que los demás puedan entrar sin cambiar sus ajustes. Termina en `@` y la
dirección de tu servidor. Si alguien escribe solo las letras, Candyplay usa el servidor que tenga seleccionado.

### Actualizarlo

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

Las salas se conservan, y la conexión se corta un momento. El proxy no necesita cambios. Se pierde lo que hayas cambiado
en `/opt/candyplay`, así que guarda tus ajustes aparte, como se explica a continuación.

### Ajustes

Ejecuta `sudo systemctl edit candyplay-rooms`, escribe `[Service]` y debajo una línea por ajuste, como
`Environment=MAX_ROOMS=100`. Después, reinícialo con `sudo systemctl restart candyplay-rooms`.

| Variable          | Por defecto | Uso                                                                      |
| ----------------- | ----------- | ------------------------------------------------------------------------ |
| `HOST`            | `127.0.0.1` | Dirección en la que escucha. Déjala si el proxy está en la misma máquina |
| `PORT`            | `8787`      | Puerto                                                                   |
| `DATA`            | `data`      | Carpeta con un archivo por sala                                          |
| `MAX_ROOMS`       | `500`       | Salas a la vez                                                           |
| `MAX_CONNECTIONS` | `2000`      | Personas conectadas a la vez                                             |

El proxy tiene que enviar `X-Forwarded-For`, como hace Caddy. Sin eso, los límites por red tratan a todos como si fueran
una sola persona.

## En Cloudflare

Basta con el plan gratuito. La primera vez, Cloudflare te pide elegir un nombre para tu dirección `workers.dev`.

```sh
npx wrangler login
npm run deploy
```

La orden muestra la dirección del servidor. Abre `/health` en ella para comprobar que responde. Al publicar una versión
nueva, las salas se conservan. Puede que alguien se desconecte un momento, y podrá volver a su sitio.

Para quitar el servidor con todas sus salas, usa `npx wrangler delete`.

Cloudflare permite 100.000 peticiones y 100.000 filas escritas al día. Simulamos tres horas con cuatro personas, y eso
da para **entre 200 y 300 salas así al día**, según cuánto pausen y lo que tarden en cargar sus archivos. No lo hemos
medido en una cuenta real.

Esa cifra cuenta 20 mensajes como una petición, como dice la página de precios de Cloudflare. Si eso no valiera para el
plan gratuito, cabrían unas 30.

Al pasar el límite, las salas dejan de funcionar hasta las 00:00 UTC. No se cobra nada. Cualquiera que conozca la
dirección del servidor puede gastar a propósito lo del día, y aquí nada lo impide.

## Privacidad

- Candyplay cifra los nombres, las fotos, los títulos y los mensajes con una clave que sale de la invitación, y el servidor los
  reparte sin tenerla. El secreto es corto para poder escribirlo, y quien lleva el servidor podría averiguarlo con
  muchísimo cálculo. La página de invitación también viene del servidor, así que uno modificado podría leer ahí el
  secreto. Pegar el enlace en Candyplay evita esa página. [Cuánto protege](PROTOCOL.md#what-that-is-worth) (en inglés).
- Hasta que termina la sala, el servidor guarda las posiciones, las horas, los ajustes y la cola compartida.
  Los nombres y los títulos están cifrados, también en la cola. Los demás ven qué episodios de la cola tienes
  disponibles. Candyplay cifra esa información y la descarta el servidor cuando te desconectas o cambia la cola.
  Los mensajes se reparten sin guardarse. Cloudflare conserva un historial de recuperación de hasta 30 días, con
  el que el dueño del servidor quizá podría restaurar una sala.
- No guarda direcciones ni registros de peticiones. En tu máquina, las direcciones están en memoria mientras alguien
  está conectado y unos dos minutos más, para los límites por red. Revisa qué registra tu proxy. Cloudflare ve las
  direcciones, y su límite las usa durante un minuto.

[El protocolo](PROTOCOL.md) explica los mensajes y los límites (en inglés).
