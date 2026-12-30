# Fence

The **`Fence`** interface of the `Fenced Frame API` contains several functions relevant to `<fencedframe>` functionality.

`Fence` objects are accessed through the `Window.fence` property, but they are only available to documents embedded inside `<fencedframe>`s (loaded via `FencedFrameConfig`s) or `<iframe>`s (loaded via opaque URNs).

> [!NOTE]
> See [How do `<fencedframe>`s work?](https://developer.mozilla.org/en-US/docs/Web/API/Fenced_frame_API#how_do_fencedframes_work) for some description around `FencedFrameConfig`s and opaque URNs.

## Instance methods

- `getNestedConfigs()` (deprecated)
  - : Returns the `FencedFrameConfig`s loaded into `<fencedframe>`s embedded inside the current `<fencedframe>`.
- `reportEvent()` (deprecated)
  - : Triggers the submission of report data via a [beacon](https://developer.mozilla.org/en-US/docs/Web/API/Beacon_API) to one or more specific URLs registered via the `registerAdBeacon()` method of the [Protected Audience API](https://privacysandbox.google.com/private-advertising/protected-audience), for the purpose of collecting ad auction results.
- `setReportEventDataForAutomaticBeacons()` (deprecated)
  - : Specifies event data that will be sent when a navigation occurs inside a `<fencedframe>`. This data will be sent via an automatic beacon to one or more specific URLs registered via the `registerAdBeacon()` method of the [Protected Audience API](https://privacysandbox.google.com/private-advertising/protected-audience), for the purpose of collecting reporting data for ad auction results.

## Examples

```js
window.fence.reportEvent({
  eventType: "click",
  eventData: JSON.stringify({ clickX: "123", clickY: "456" }),
  destination: ["buyer", "seller"],
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Fence. Licence: CC BY-SA 2.5, code examples CC0.
