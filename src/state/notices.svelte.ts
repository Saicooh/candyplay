/** Avisos breves y la tarea en curso. Comparten el mismo lugar en pantalla. */
class Notices {
  text = $state('')
  busy = $state('')
  #timer: ReturnType<typeof setTimeout> | undefined
  show(text: string) {
    this.text = text
    clearTimeout(this.#timer)
    this.#timer = setTimeout(() => (this.text = ''), 5500)
  }
  fail = (e: unknown) => {
    this.busy = ''
    this.show(String(e))
  }
}
export const notices = new Notices()
