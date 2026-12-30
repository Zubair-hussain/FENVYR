# CanvasRenderingContext2D: drawImage() method: Notes

- `drawImage()` only works correctly on an `HTMLVideoElement`
  when its `HTMLMediaElement.readyState` is greater than 1 (i.e.,
  **seek** event fired after setting the `currentTime`
  property).
- `drawImage()` will always use the source element's _intrinsic size in
  CSS pixels_ when drawing, cropping, and/or scaling.
- In some older browser versions, `drawImage()` will ignore all EXIF
  metadata in images, including the Orientation. This behavior is especially troublesome
  on iOS devices. You should detect the Orientation yourself and use
  `rotate()` to make it right.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/drawImage. Licence: CC BY-SA 2.5, code examples CC0.
