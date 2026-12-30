# CSS Font Loading API: Concepts and usage

CSS stylesheets allow authors to use custom fonts; specifying fonts to download using the `@font-face` rule, and applying them to elements with the `font-family` property.
The point at which a font is downloaded is controlled by the user agent.
Most agents only fetch and load fonts when they are first needed, which can result in a perceptible delay.

The CSS Font Loading API overcomes this problem by letting authors control and track when a font face is fetched and loaded, and when it is added to the font face set owned by the document or worker.
Adding a font face to the document or worker font face set allows the user agent to fetch and load the associated font resource automatically if needed.
A font face can be loaded either before or after it is added to a font face set, but it _must_ be added to the set before it can be used for drawing.

Font faces are defined in `FontFace` objects, which specify a binary or URL font source and other properties of font in much the same way as the CSS `@font-face` rule.
`FontFace` objects are added to the document or worker `FontFaceSet` using `Document.fonts` and `WorkerGlobalScope.fonts`, respectively.
Authors can trigger download of fonts using either `FontFace` or `FontFaceSet`, and monitor loading completion.
`FontFaceSet` can additionally be used to determine when all fonts required by a page have loaded and the document layout is complete.

The `FontFace.status` property indicates the font face loading status: `unloaded`, `loading`, `loaded` or `failed`.
This status is initially `unloaded`.
It is set to `loading` when the file is being downloaded or the font data is being processed, and to `failed` if the font definition is invalid or the font data cannot be loaded.
The status is set to `loaded` when the font face data has been successfully fetched (if needed) and loaded.

### Defining a font face

Font faces are created using the [`FontFace` constructor](https://developer.mozilla.org/en-US/docs/Web/API/FontFace/FontFace), which takes as parameters: the font family, the font source, and optional descriptors.
The format and grammar of these arguments is the same as the equivalent `@font-face` definition.

The font source can either be binary data in an [`ArrayBuffer`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/ArrayBuffer) or a font resource at a URL.
A typical font face definition using a URL source might be as shown below.
Note that the `url()` function is required for URL font sources.

```js
const font = new FontFace("my-font", 'url("my-font.woff")', {
  style: "italic",
  weight: "400",
  stretch: "condensed",
});
```

> [!NOTE]
> As with `@font-face`, some descriptors represent the expected data in the font data and are used for font matching, while others actually set/define properties of the generated font face.
> For example, setting the `style` to "italic" indicates that the file contains italic fonts; it is up to the author to specify a file for which this is true.

Font faces with a _binary source_ are automatically loaded if the font definition is valid and the font data can be loaded — `FontFace.status` is set to `loaded` on success and `failed` otherwise.
Font faces with a URL source are validated but not automatically loaded — `FontFace.status` is set `unloaded` if the font face definition is valid and `failed` otherwise.

### Adding a font to a document or worker

Font faces are usually added to the document or worker `FontFaceSet` to allow the user agent to automatically load the font when needed, and _must_ be added in order for the font to be used for rendering text.

The code below shows a font face being added to the document.

```js
// Define a FontFace
const font = new FontFace("my-font", 'url("my-font.woff")', {
  style: "italic",
  weight: "400",
  stretch: "condensed",
});

// Add to the document.fonts (FontFaceSet)
document.fonts.add(font);
```

### Loading a font

A font face can be loaded manually by calling `FontFace.load()`, or by calling `FontFaceSet.load()` if the font face has been added to the `FontFaceSet`.
Note that attempting to load an already-loaded font has no effect.

The code below shows how to define a font face, add it to the document fonts, and then initiate a font load.

```js
// Define a FontFace
const font = new FontFace("my-font", 'url("my-font.woff")');

// Add to the document.fonts (FontFaceSet)
document.fonts.add(font);

// Load the font
font.load();

// Wait until the fonts are all loaded
document.fonts.ready.then(() => {
  // Use the font to render text (for example, in a canvas)
});
```

Note that the `font.load()` returns a promise, so we could have handled the completion of font loading by chaining `then` afterwards.
Using [`document.fonts.ready`](https://developer.mozilla.org/en-US/docs/Web/API/FontFaceSet/ready) can be better in some circumstances, as it is only called when all fonts in the document have been resolved and layout is complete.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSS_Font_Loading_API. Licence: CC BY-SA 2.5, code examples CC0.
