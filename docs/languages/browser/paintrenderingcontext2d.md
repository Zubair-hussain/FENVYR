# PaintRenderingContext2D

The **`PaintRenderingContext2D`** interface of the [CSS Painting API](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Painting_API) is the API's rendering context for drawing to the bitmap. It implements a subset of the `CanvasRenderingContext2D` API, with the following exceptions:

- It doesn't implement the [`CanvasImageData` pixel manipulation](https://developer.mozilla.org/en-US/docs/Web/API/CanvasRenderingContext2D#pixel_manipulation), [`CanvasUserInterface` focus](https://developer.mozilla.org/en-US/docs/Web/API/CanvasRenderingContext2D/drawFocusIfNeeded), [`CanvasText` text drawing](https://developer.mozilla.org/en-US/docs/Web/API/CanvasRenderingContext2D), or [`CanvasTextDrawingStyles` text style](https://developer.mozilla.org/en-US/docs/Web/API/CanvasRenderingContext2D#text_styles) interface methods.
- The output bitmap is the size of the object it is rendering to.
- The value `currentColor`, when used as a color, is treated as opaque black.

The interface is only available in `PaintWorkletGlobalScope`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PaintRenderingContext2D. Licence: CC BY-SA 2.5, code examples CC0.
