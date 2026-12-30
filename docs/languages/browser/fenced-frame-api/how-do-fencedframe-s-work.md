# Fenced Frame API: How do <fencedframe>s work?

As mentioned above, you don't control the content embedded in a `<fencedframe>` directly via regular script.

To set what content will be shown in a `<fencedframe>`, a utilizing API (such as [Protected Audience](https://privacysandbox.google.com/private-advertising/protected-audience) or [Shared Storage](https://privacysandbox.google.com/private-advertising/shared-storage)) generates a `FencedFrameConfig` object, which is then set via JavaScript as the value of the `<fencedframe>`'s `HTMLFencedFrameElement.config` property.

The following example gets a `FencedFrameConfig` from a Protected Audience API's ad auction, which is then used to display the winning ad in a `<fencedframe>`:

```js
const frameConfig = await navigator.runAdAuction({
  // … auction configuration
  resolveToConfig: true,
});

const frame = document.createElement("fencedframe");
frame.config = frameConfig;
```

`resolveToConfig: true` must be passed in to the `runAdAuction()` call to obtain a `FencedFrameConfig` object. If `resolveToConfig` is set to `false`, the resulting `Promise` will resolve to an opaque [URN](https://developer.mozilla.org/en-US/docs/Web/URI/Reference/Schemes/urn) (for example `urn:uuid:c36973b5-e5d9-de59-e4c4-364f137b3c7a`) that can only be used in an `<iframe>`.

Either way, the browser stores a URL containing the target location of the content to embed — mapped to the opaque URN, or the `FencedFrameConfig`'s internal `url` property. The URL value cannot be read by JavaScript running in the embedding context.

> [!NOTE]
> Support is provided for opaque URNs in `<iframe>`s to ease migration of existing implementations over to [privacy sandbox](https://privacysandbox.google.com/) APIs. This support is intended to be temporary and will be removed in the future as adoption grows.

> [!NOTE]
> `FencedFrameConfig` has a `setSharedStorageContext()` method that is used to pass in data from the embedding document to the `<fencedframe>`'s shared storage. It could for example be accessed in a `Worklet` via the `<fencedframe>` and used to generate a report. See the [Shared Storage API](https://privacysandbox.google.com/private-advertising/shared-storage) for more details.

### Accessing fenced frame functionality on the `Fence` object

Inside documents embedded in `<fencedframe>`s, JavaScript has access to a `Window.fence` property that returns a `Fence` instance for that document. This object contains several functions specifically relevant to fenced frame API functionality.
For example, `Fence.reportEvent()` provides a way to trigger the submission of report data via a [beacon](https://developer.mozilla.org/en-US/docs/Web/API/Beacon_API) to one or more specified URLs, in order to report ad views and clicks.

### Permissions policy

Only specific features designed to be used in `<fencedframe>`s can be enabled via permissions policies set on them; other policy-controlled features are not available in this context. See [Permissions policies available to fenced frames](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/fencedframe#permissions_policies_available_to_fenced_frames) for more details.

### HTTP headers

A `Sec-Fetch-Dest` header with a value of `fencedframe` will be set for any requests made from inside a `<fencedframe>`, including child `<iframe>`s embedded within a `<fencedframe>`.

```http
Sec-Fetch-Dest: fencedframe
```

The server must set a `Supports-Loading-Mode` response header with a value of `fenced-frame` for any document intended to be loaded into a `<fencedframe>`, or `<iframe>` embedded within a `<fencedframe>`.

```http
Supports-Loading-Mode: fenced-frame
```

Other effects of fenced frames on HTTP headers are as follows:

- [User-agent client hints](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Client_hints#user_agent_client_hints) are not available inside fenced frames because they rely on [permissions policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Permissions_Policy) delegation, which could be used to leak data.
- Strict [`Cross-Origin-Opener-Policy`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Cross-Origin-Opener-Policy) settings are enforced on new browsing contexts opened from inside fenced frames, otherwise they could be used to leak information to other origins. Any new window opened from inside a fenced frame will have [`rel="noopener"`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel/noopener) and `Cross-Origin-Opener-Policy: same-origin` set to ensure that `Window.opener` returns `null` and place it in its own browsing context group.
- [`Content-Security-Policy: fenced-frame-src`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/fenced-frame-src) has been added for specifying valid sources for nested browsing contexts loaded into `<fencedframe>` elements.
- [`Content-Security-Policy: sandbox`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/sandbox) custom settings cannot be inherited by fenced frames, to mitigate privacy issues. For a fenced frame to load, you need to specify no `sandbox` CSP (which implies the below values), or specify the following sandbox values:
  - `allow-same-origin`
  - `allow-forms`
  - `allow-scripts`
  - `allow-popups`
  - `allow-popups-to-escape-sandbox`
  - `allow-top-navigation-by-user-activation`

### `beforeunload` and `unload` events

[`beforeunload`](https://developer.mozilla.org/en-US/docs/Web/API/Window/beforeunload_event) and [`unload`](https://developer.mozilla.org/en-US/docs/Web/API/Window/unload_event) events do not fire on fenced frames, because they can leak information in the form of a page deletion timestamp. Implementations aim to eliminate as many potential leakages as possible.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Fenced_frame_API. Licence: CC BY-SA 2.5, code examples CC0.
