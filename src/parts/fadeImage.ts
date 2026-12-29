// Wait for load before decoding so offscreen covers keep native lazy loading.
// A card can be reused for a different day while the previous image is decoding.
export function fadeImage(source: string) {
  return (image: HTMLImageElement) => {
    let active = true
    async function loaded() {
      try {
        await image.decode()
      } catch {
        // A changed source cancels decode. Some WebViews also reject valid cached images.
      }
      if (active && image.complete && image.naturalWidth) image.dataset.picture = 'ready'
    }
    function failed() {
      image.dataset.picture = 'failed'
    }
    image.dataset.picture = 'loading'
    image.addEventListener('load', loaded)
    image.addEventListener('error', failed)
    if (image.complete && image.getAttribute('src') === source) {
      if (image.naturalWidth) void loaded()
      else failed()
    }
    return () => {
      active = false
      image.removeEventListener('load', loaded)
      image.removeEventListener('error', failed)
    }
  }
}
