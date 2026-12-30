# Pixel manipulation with canvas: Saving images

The `HTMLCanvasElement` provides a `toDataURL()` method, which is useful when saving images. It returns a [data URL](https://developer.mozilla.org/en-US/docs/Web/URI/Reference/Schemes/data) containing a representation of the image in the format specified by the `type` parameter (defaults to [PNG](https://en.wikipedia.org/wiki/Portable_Network_Graphics)). The returned image is in a resolution of 96 dpi.

> [!NOTE]
> Be aware that if the canvas contains any pixels that were obtained from another origin without using CORS, the canvas is **tainted** and its contents can no longer be read and saved.
> See [Security and tainted canvases](https://developer.mozilla.org/en-US/docs/Web/HTML/How_to/CORS_enabled_image#security_and_tainted_canvases).

- `canvas.toDataURL('image/png')`
  - : Default setting. Creates a PNG image.
- `canvas.toDataURL('image/jpeg', quality)`
  - : Creates a JPG image. Optionally, you can provide a quality in the range from 0 to 1, with one being the best quality and with 0 almost not recognizable but small in file size.

Once you have generated a data URL from your canvas, you are able to use it as the source of any `<img>` or put it into a hyperlink with a [download attribute](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/a#download) to save it to disc, for example.

You can also create a `Blob` from the canvas.

- `canvas.toBlob(callback, type, encoderOptions)`
  - : Creates a `Blob` object representing the image contained in the canvas.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Canvas_API/Tutorial/Pixel_manipulation_with_canvas. Licence: CC BY-SA 2.5, code examples CC0.
