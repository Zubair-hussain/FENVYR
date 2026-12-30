# HTMLImageElement: Instance properties

_Inherits properties from its parent, `HTMLElement`._

- `HTMLImageElement.alt`
  - : A string that reflects the [`alt`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/img#alt) HTML attribute, thus indicating the alternate fallback content to be displayed if the image has not been loaded.
- `HTMLImageElement.attributionSrc`  (deprecated) (not standard)
  - : Gets and sets the [`attributionsrc`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/img#attributionsrc) attribute on an `<img>` element programmatically, reflecting the value of that attribute. `attributionsrc` specifies that you want the browser to send an `Attribution-Reporting-Eligible` header along with the image request. On the server-side this is used to trigger sending an `Attribution-Reporting-Register-Source` or `Attribution-Reporting-Register-Trigger` header in the response, to register an image-based [attribution source](https://developer.mozilla.org/en-US/docs/Web/API/Attribution_Reporting_API/Registering_sources#html-based_event_sources) or [attribution trigger](https://developer.mozilla.org/en-US/docs/Web/API/Attribution_Reporting_API/Registering_triggers#html-based_attribution_triggers), respectively.
- `HTMLImageElement.complete` (read-only)
  - : Returns a boolean value that is `true` if the browser has finished fetching the image, whether successful or not. That means this value is also `true` if the image has no `src` value indicating an image to load.
- `HTMLImageElement.crossOrigin`
  - : A string specifying the CORS setting for this image element. See [CORS settings attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/crossorigin) for further details. This may be `null` if CORS is not used.
- `HTMLImageElement.currentSrc` (read-only)
  - : Returns a string representing the URL from which the currently displayed image was loaded. This may change as the image is adjusted due to changing conditions, as directed by any [media queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Media_queries) which are in place.
- `HTMLImageElement.decoding`
  - : An optional string representing a hint given to the browser on how it should decode the image. If this value is provided, it must be one of the possible permitted values: `sync` to decode the image synchronously, `async` to decode it asynchronously, or `auto` to indicate no preference (which is the default). Read the `decoding` page for details on the implications of this property's values.
- `HTMLImageElement.fetchPriority`
  - : An optional string representing a hint given to the browser on how it should prioritize fetching of the image relative to other images. If this value is provided, it must be one of the possible permitted values: `high` to fetch at a high priority, `low` to fetch at a low priority, or `auto` to indicate no preference (which is the default).
- `HTMLImageElement.height`
  - : An integer value that reflects the [`height`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/img#height) HTML attribute, indicating the rendered height of the image in CSS pixels.
- `HTMLImageElement.isMap`
  - : A boolean value that reflects the [`ismap`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/img#ismap) HTML attribute, indicating that the image is part of a server-side image map. This is different from a client-side image map, specified using an `<img>` element and a corresponding `<map>` which contains `<area>` elements indicating the clickable areas in the image. The image _must_ be contained within an `<a>` element; see the `ismap` page for details.
- `HTMLImageElement.loading`
  - : A string indicating whether the browser should load the image immediately (`eager`) or when it is needed (`lazy`).
- `HTMLImageElement.naturalHeight` (read-only)
  - : Returns an integer value representing the intrinsic height of the image in CSS pixels, if it is available; else, it shows `0`. This is the height the image would be if it were rendered at its natural full size.
- `HTMLImageElement.naturalWidth` (read-only)
  - : An integer value representing the intrinsic width of the image in CSS pixels, if it is available; otherwise, it will show `0`. This is the width the image would be if it were rendered at its natural full size.
- `HTMLImageElement.referrerPolicy`
  - : A string that reflects the [`referrerpolicy`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/img#referrerpolicy) HTML attribute, which tells the user agent how to decide which referrer to use in order to fetch the image. Read this article for details on the possible values of this string.
- `HTMLImageElement.sizes`
  - : A string reflecting the [`sizes`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/img#sizes) HTML attribute. This string specifies a list of comma-separated conditional sizes for the image; that is, for a given viewport size, a particular image size is to be used. Read the documentation on the `sizes` page for details on the format of this string.
- `HTMLImageElement.src`
  - : A string that reflects the [`src`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/img#src) HTML attribute, which contains the full URL of the image including base URI. You can load a different image into the element by changing the URL in the `src` attribute.
- `HTMLImageElement.srcset`
  - : A string reflecting the [`srcset`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/img#srcset) HTML attribute. This specifies a list of candidate images, separated by commas (`',', U+002C COMMA`). Each candidate image is a URL followed by a space, followed by a specially-formatted string indicating the size of the image. The size may be specified either the width or a size multiple. Read the `srcset` page for specifics on the format of the size substring.
- `HTMLImageElement.useMap`
  - : A string reflecting the [`usemap`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/img#usemap) HTML attribute, containing the page-local URL of the `<map>` element describing the image map to use. The page-local URL is a pound (hash) symbol (`#`) followed by the `name` of the `<map>` element, such as `#my-map-element`. The `<map>` in turn contains `<area>` elements indicating the clickable areas in the image.
- `HTMLImageElement.width`
  - : An integer value that reflects the [`width`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/img#width) HTML attribute, indicating the rendered width of the image in CSS pixels.
- `HTMLImageElement.x` (read-only)
  - : An integer indicating the horizontal offset of the left border edge of the image's CSS layout box relative to the origin of the `<html>` element's containing block.
- `HTMLImageElement.y` (read-only)
  - : The integer vertical offset of the top border edge of the image's CSS layout box relative to the origin of the `<html>` element's containing block.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLImageElement. Licence: CC BY-SA 2.5, code examples CC0.
