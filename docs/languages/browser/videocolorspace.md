# VideoColorSpace

The **`VideoColorSpace`** interface of the `WebCodecs API` represents the color space of a video.

## Constructor

- `VideoColorSpace()`
  - : Creates a new `VideoColorSpace` object.

## Instance properties

- `VideoColorSpace.primaries` (read-only)
  - : A string containing the color primary describing the color gamut of a video sample.
- `VideoColorSpace.transfer` (read-only)
  - : A string containing the transfer characteristics of video samples.
- `VideoColorSpace.matrix` (read-only)
  - : A string containing the matrix coefficients describing the relationship between sample component values and color coordinates.
- `VideoColorSpace.fullRange` (read-only)
  - : A `Boolean`. If `true` indicates that full-range color values are used.

## Instance methods

- `VideoColorSpace.toJSON()`
  - : Returns a JSON-serializable plain object representing the `VideoColorSpace` object. Automatically called by `JSON.stringify()`.

## Examples

In the following example, `colorSpace` is a `VideoColorSpace` object returned from `VideoFrame`. The object is then printed to the console.

```js
let colorSpace = VideoFrame.colorSpace;
console.log(colorSpace);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/VideoColorSpace. Licence: CC BY-SA 2.5, code examples CC0.
