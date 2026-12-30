import { ALPHABET } from './protocol.ts'

export function newCode() {
  let code = ''
  while (code.length < 8) {
    const [byte] = crypto.getRandomValues(new Uint8Array(1))
    // 248 is the largest multiple of 31 that fits; above it, some letters would come up more often.
    if (byte < 248) code += ALPHABET[byte % 31]
  }
  return code
}

/** An IPv6 home gets up to a whole /56, so counting single addresses, or even each /64, would limit nobody. */
export function network(address: string) {
  // How a server that listens on IPv6 sees an IPv4 address.
  const ip = address.replace(/^::ffff:(?=\d+\.)/i, '')
  if (!ip.includes(':')) return ip
  const [left, right = []] = ip.split('::').map((half) => half.split(':').filter(Boolean))
  const zeros = Array<string>(Math.max(0, 8 - left.length - right.length)).fill('0')
  const [a, b, c, d] = [...left, ...zeros, ...right].map((group) => parseInt(group, 16))
  return [a, b, c, d & 0xff00].map((group) => group.toString(16)).join(':')
}
