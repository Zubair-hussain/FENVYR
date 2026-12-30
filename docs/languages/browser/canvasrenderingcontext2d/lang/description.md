# CanvasRenderingContext2D: lang property: Description

Sometimes, you need to set a language for a canvas rendering context so that it knows how to render language-dependent features: for example, some fonts have certain characters rendered differently in different languages. An on-screen canvas context (`CanvasRenderingContext2D`) is always associated with a particular `<canvas>` element, so whenever you render content using it, it can derive the language from the value of the `<canvas>` element's `lang` attribute.

However, an off-screen canvas context (`OffscreenCanvasRenderingContext2D`) renders its content before it is associated with a `<canvas>` element, so it can't derive a rendering language from the `lang` attribute of the `<canvas>` element. The `lang` property addresses this issue, allowing you to set a language directly on a canvas rendering context, whether you are using an on-screen or off-screen canvas.

### The `inherit` value

When the `inherit` value is used, the language of the canvas context is inherited from the [`lang`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/lang) attribute of the nearest-available HTML source:

- In the case of an on-screen context, or an off-screen context that was transferred from an on-screen context, this will be the originating `<canvas>` element, provided it has a valid `lang` attribute set.
- If a `lang` attribute is not available on an associated `<canvas>` element, which could be the case for an on- or off-screen context, this will be the nearest available ancestor with an explicit `lang` set, which is commonly the document root.

Due to technical limitations, the `inherit` value behaves differently for on-screen and off-screen canvases:

- For on-screen canvases, the `lang` value of the context is inherited when the associated `CanvasRenderingContext2D` object is first created, and is updated dynamically if the `lang` attribute of the associated canvas is updated (either directly or by inheritance).
- For off-screen canvases, the `lang` value is inherited when the associated `OffscreenCanvasRenderingContext2D` object is first created "as a snapshot"; subsequent updates to the `lang` attribute from which the offscreen context inherited its value do not change its `lang` attribute.
  For this reason, the language of an off-screen canvas can only be changed by setting its `lang` value explicitly.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/lang. Licence: CC BY-SA 2.5, code examples CC0.
