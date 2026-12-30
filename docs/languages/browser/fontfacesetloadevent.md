# FontFaceSetLoadEvent

The **`FontFaceSetLoadEvent`** interface of the [CSS Font Loading API](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Font_Loading_API) represents events fired at a `FontFaceSet` after it starts loading font faces.

Events are fired when font loading starts ([`loading`](https://developer.mozilla.org/en-US/docs/Web/API/FontFaceSet/loading_event)), loading completes ([`loadingdone`](https://developer.mozilla.org/en-US/docs/Web/API/FontFaceSet/loadingdone_event)) or there is an error loading one of the fonts ([`loadingerror`](https://developer.mozilla.org/en-US/docs/Web/API/FontFaceSet/loadingerror_event)).

## Constructor

- `FontFaceSetLoadEvent()`
  - : Creates a new `FontFaceSetLoadEvent` object.

## Instance properties

_Also inherits properties from its parent `Event`_.

- `FontFaceSetLoadEvent.fontfaces` (read-only)
  - : Returns an array of `FontFace` instances.
    Depending on the event, the array will contain font faces that are loading (`loading`), have successfully loaded (`loadingdone`), or have failed to load (`loadingerror`).

## Instance methods

_Inherits methods from its parent, `Event`_.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/FontFaceSetLoadEvent. Licence: CC BY-SA 2.5, code examples CC0.
