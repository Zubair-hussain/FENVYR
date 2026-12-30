# CSSOM view

The **CSSOM view** module lets you manipulate the visual view of a document, including getting the position of element layout boxes, obtaining the width or height of the viewport through script, and also scrolling an element.

## Reference

### Events

- `Window` events:
  - `resize`
- `VisualViewport` events:
  - `resize`
  - `scroll`
  - `scrollend`
- `Document` events
  - `scroll`
  - `scrollend`
- `Element` events
  - `scroll`
  - `scrollend`
- `MediaQueryList` events
  - `change`

### Glossary terms

- Viewport
- Layout viewport
- Visual viewport

### API

For the JavaScript API defined by this module, see the [CSSOM view API](https://developer.mozilla.org/en-US/docs/Web/API/CSSOM_view_API) documentation.

## Guides

- [Coordinate systems](https://developer.mozilla.org/en-US/docs/Web/API/CSSOM_view_API/Coordinate_systems)
  - : The coordinate systems used to specify a position in a display context such as a window on a monitor, a viewport on a mobile device, or a position on a sheet of paper when printing.
- [Viewport concepts](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/CSSOM_view/Viewport_concepts)
  - : The concept of the viewport — what it is, its impact in terms of CSS, SVG, and mobile devices — and the difference between the visual viewport and the layout viewport.

## Related concepts

- `zoom`
- `<meta>`

### Glossary terms

- CSS object model (CSSOM)
- CSS pixel
- Scroll container

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/CSSOM_view. Licence: CC BY-SA 2.5, code examples CC0.
