# Navigator: windowControlsOverlay property

The **`windowControlsOverlay`** read-only property of the `Navigator`
interface returns the `WindowControlsOverlay` interface, which exposes
information about the title bar geometry in desktop Progressive Web Apps that use the [Window Controls Overlay API](https://developer.mozilla.org/en-US/docs/Web/API/Window_Controls_Overlay_API).

Progressive Web Apps installed on desktop Operating Systems can opt-in to the
Window Controls Overlay feature by using the `window-controls-overlay` value in the
[`display_override`](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest/Reference/display_override) web app manifest member.

Doing so hides the default window title bar and gives the app access to the full area
of the app window.

## Value

The `WindowControlsOverlay` interface.

## Examples

```js
if ("windowControlsOverlay" in navigator) {
  const rect = navigator.windowControlsOverlay.getTitlebarAreaRect();
  // Do something with the title bar area rectangle.
} else {
  // The Window Controls Overlay feature is not available.
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/windowControlsOverlay. Licence: CC BY-SA 2.5, code examples CC0.
