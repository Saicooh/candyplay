export type Shortcut = { id: string; name: string; where: 'Biblioteca' | 'Vídeo'; key: string }
/** Las teclas usan los nombres de mpv, que recibe tal cual las del vídeo. */
export const shortcuts: Shortcut[] = [
  { id: 'search', name: 'Buscar una serie', where: 'Biblioteca', key: 'Ctrl+k' },
  { id: 'open', name: 'Abrir un archivo', where: 'Biblioteca', key: 'Ctrl+o' },
  { id: 'folder', name: 'Añadir una carpeta', where: 'Biblioteca', key: 'Ctrl+O' },
  { id: 'pause', name: 'Reproducir o pausar', where: 'Vídeo', key: 'SPACE' },
  { id: 'back', name: 'Retroceder', where: 'Vídeo', key: 'LEFT' },
  { id: 'forward', name: 'Avanzar', where: 'Vídeo', key: 'RIGHT' },
  { id: 'louder', name: 'Subir el volumen', where: 'Vídeo', key: 'UP' },
  { id: 'quieter', name: 'Bajar el volumen', where: 'Vídeo', key: 'DOWN' },
  { id: 'mute', name: 'Silenciar', where: 'Vídeo', key: 'm' },
  { id: 'tracks', name: 'Abrir pistas', where: 'Vídeo', key: 's' },
  { id: 'next', name: 'Siguiente episodio', where: 'Vídeo', key: 'n' },
  { id: 'list', name: 'Lista de episodios y cola', where: 'Vídeo', key: 'l' },
  { id: 'intro', name: 'Saltar introducción o créditos, o deshacerlo', where: 'Vídeo', key: 'o' },
  { id: 'marks', name: 'Marcar introducción y créditos', where: 'Vídeo', key: 'k' },
  { id: 'phrase', name: 'Buscar una frase', where: 'Vídeo', key: 'p' },
  { id: 'again', name: 'Repetir la última frase', where: 'Vídeo', key: 'a' },
  { id: 'smooth', name: 'Alternar Original y Fluido', where: 'Vídeo', key: 'i' },
  { id: 'compare', name: 'Comparar los últimos diez segundos', where: 'Vídeo', key: 'r' },
  { id: 'scale', name: 'Alternar el escalado de vídeos pequeños', where: 'Vídeo', key: 'e' },
  { id: 'full', name: 'Pantalla completa', where: 'Vídeo', key: 'f' },
  { id: 'float', name: 'Ventana flotante', where: 'Vídeo', key: 'w' },
  { id: 'shot', name: 'Guardar fotograma', where: 'Vídeo', key: 'c' },
  { id: 'defect', name: 'Marcar un defecto de imagen', where: 'Vídeo', key: 'b' },
  { id: 'time', name: 'Decir el tiempo', where: 'Vídeo', key: 't' },
  { id: 'hide', name: 'Ocultar los controles', where: 'Vídeo', key: 'h' },
  { id: 'diagnosis', name: 'Diagnóstico', where: 'Vídeo', key: 'd' },
  { id: 'help', name: 'Ayuda del reproductor', where: 'Vídeo', key: 'F1' },
  { id: 'quit', name: 'Volver a la biblioteca', where: 'Vídeo', key: 'q' },
]
const special: Record<string, string> = {
  ' ': 'SPACE',
  '#': 'SHARP',
  ArrowLeft: 'LEFT',
  ArrowRight: 'RIGHT',
  ArrowUp: 'UP',
  ArrowDown: 'DOWN',
  PageUp: 'PGUP',
  PageDown: 'PGDWN',
  Home: 'HOME',
  End: 'END',
  Insert: 'INS',
  Delete: 'DEL',
  Backspace: 'BS',
}
type KeyPress = Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'altKey' | 'shiftKey'>
/** Nombre de la tecla pulsada, o vacío si solo es un modificador o está reservada. */
export function keyName(e: KeyPress) {
  let base = special[e.key] ?? ''
  const named = base && base !== 'SHARP'
  if (!base && [...e.key].length === 1) base = e.shiftKey ? e.key.toUpperCase() : e.key.toLowerCase()
  if (!base && /^F\d+$/.test(e.key)) base = e.key
  if (!base) return ''
  const shift = e.shiftKey && (named || base.length > 1)
  return (e.ctrlKey ? 'Ctrl+' : '') + (e.altKey ? 'Alt+' : '') + (shift ? 'Shift+' : '') + base
}
const caps: Record<string, string> = {
  SPACE: 'Espacio',
  SHARP: '#',
  LEFT: '←',
  RIGHT: '→',
  UP: '↑',
  DOWN: '↓',
  PGUP: 'Re Pág',
  PGDWN: 'Av Pág',
  HOME: 'Inicio',
  END: 'Fin',
  INS: 'Insert',
  DEL: 'Supr',
  BS: 'Retroceso',
  Shift: 'Mayús',
}
export function keyCaps(name: string): string[] {
  if (!name) return []
  // La propia tecla puede ser «+»
  const parts = name.endsWith('+')
    ? [...name.slice(0, -1).split('+').filter(Boolean), '+']
    : name.split('+')
  const last = parts.pop()!
  const upper = last.length === 1 && last !== last.toLowerCase()
  return [...parts, ...(upper ? ['Shift'] : []), last].map(
    (p) => caps[p] ?? (p.length === 1 ? p.toUpperCase() : p),
  )
}
