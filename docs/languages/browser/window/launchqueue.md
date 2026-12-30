# Window: launchQueue property

> This is experimental.

The `launchQueue` read-only property of the `Window` interface provides access to the `LaunchQueue` class, which allows custom launch navigation handling to be implemented in a [progressive web app](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps) (PWA), with the handling context signified by the [`launch_handler`](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest/Reference/launch_handler) manifest field `client_mode` value.

The custom launch navigation handling functionality is controlled by the properties of the `LaunchParams` object passed into the `LaunchQueue.setConsumer()` callback function.

## Value

A `LaunchQueue` object instance.

## Examples

```js
if ("launchQueue" in window) {
  window.launchQueue.setConsumer((launchParams) => {
    if (launchParams.targetURL) {
      const params = new URL(launchParams.targetURL).searchParams;

      // Assuming a music player app that gets a track passed to it to be played
      const track = params.get("track");
      if (track) {
        audio.src = track;
        title.textContent = new URL(track).pathname.substring(1);
        audio.play();
      }
    }
  });
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/launchQueue. Licence: CC BY-SA 2.5, code examples CC0.
