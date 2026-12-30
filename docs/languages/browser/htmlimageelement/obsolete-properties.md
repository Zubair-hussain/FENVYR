# HTMLImageElement: Obsolete properties

- `HTMLImageElement.align` (deprecated)
  - : A string indicating the alignment of the image with respect to the surrounding context. The possible values are `"left"`, `"right"`, `"justify"`, and `"center"`. This is obsolete; you should instead use CSS (such as `text-align`, which works with images despite its name) to specify the alignment.
- `HTMLImageElement.border` (deprecated)
  - : A string which defines the width of the border surrounding the image. This is deprecated; use the CSS `border` property instead.
- `HTMLImageElement.hspace` (deprecated)
  - : An integer value which specifies the amount of space (in pixels) to leave empty on the left and right sides of the image.
- `HTMLImageElement.longDesc` (deprecated)
  - : A string specifying the URL at which a long description of the image's contents may be found. This is used to turn the image into a hyperlink automatically. Modern HTML should instead place an `<img>` inside an `<a>` element defining the hyperlink.
- `HTMLImageElement.name` (deprecated)
  - : A string representing the name of the element.
- `HTMLImageElement.vspace` (deprecated)
  - : An integer value specifying the amount of empty space, in pixels, to leave above and below the image.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLImageElement. Licence: CC BY-SA 2.5, code examples CC0.
