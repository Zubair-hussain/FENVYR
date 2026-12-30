# `<meta name="viewport">` HTML attribute value: Examples

### Using a meta viewport size

The following example indicates to the browser that the page should be rendered at the device width:

```html
<meta name="viewport" content="width=device-width" />
```

### Using a media query with a viewport meta

The following `content` value uses multiple keywords that hint to the browser to use fullscreen mode, along with `viewport-fit`, which helps avoid display cutouts such as mobile device notches:

```html
<meta name="viewport" content="width=device-width, viewport-fit=cover" />
```

### The effect of interactive UI widgets

Interactive UI widgets of the browser can influence the size of the page's viewports. The most common such UI widget is a virtual keyboard. To control which resize behavior the browser should use, set the `interactive-widget` property.

By default, the virtual keyboard only resizes the visual viewport, which doesn't affect the layout of the page. You can make the page's layout adapt to the presence of the virtual keyboard by setting the `interactive-widget` property to `resizes-content`:

```html
<meta name="viewport" content="interactive-widget=resizes-content" />
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/meta/name/viewport. Licence: CC BY-SA 2.5, code examples CC0.
