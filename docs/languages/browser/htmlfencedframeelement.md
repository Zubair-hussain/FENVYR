# HTMLFencedFrameElement

The **`HTMLFencedFrameElement`** interface represents a `<fencedframe>` element in JavaScript and provides configuration properties.

## Instance properties

_Inherits properties from its parent, `HTMLElement`._

- `HTMLFencedFrameElement.allow` (deprecated)
  - : Gets and sets the value of the corresponding `<fencedframe>` `allow` attribute, which represents a [Permissions Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Permissions_Policy) applied to the content when it is first embedded.
- `HTMLFencedFrameElement.config` (deprecated)
  - : a `FencedFrameConfig` object, which represents the navigation of a `<fencedframe>`, i.e., what content will be displayed in it. A `FencedFrameConfig` is returned from a source such as the [Protected Audience API](https://privacysandbox.google.com/private-advertising/protected-audience).
- `HTMLFencedFrameElement.height` (deprecated)
  - : Gets and sets the value of the corresponding `<fencedframe>` `height` attribute, which specifies the height of the element.
- `HTMLFencedFrameElement.width` (deprecated)
  - : Gets and sets the value of the corresponding `<fencedframe>` `width` attribute, which specifies the width of the element.

## Examples

To set what content will be shown in a `<fencedframe>`, a utilizing API (such as [Protected Audience](https://privacysandbox.google.com/private-advertising/protected-audience) or [Shared Storage](https://privacysandbox.google.com/private-advertising/shared-storage)) generates a `FencedFrameConfig` object, which is then set as the value of the `<fencedframe>`'s `config` property.

The following example gets a `FencedFrameConfig` from a Protected Audience API's ad auction, which is then used to display the winning ad in a `<fencedframe>`:

```js
const frameConfig = await navigator.runAdAuction({
  // … auction configuration
  resolveToConfig: true,
});

const frame = document.createElement("fencedframe");
frame.config = frameConfig;
```

> [!NOTE]
> `resolveToConfig: true` must be passed in to the `runAdAuction()` call to obtain a `FencedFrameConfig` object. If it is not set, the resulting `Promise` will resolve to a URN that can only be used in an `<iframe>`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLFencedFrameElement. Licence: CC BY-SA 2.5, code examples CC0.
