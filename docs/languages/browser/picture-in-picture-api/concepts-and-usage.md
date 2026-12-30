# Picture-in-Picture API: Concepts and usage

It is often helpful to play video in a separate window to the rest of your website, allowing you to continue to watch while keeping associated app content in view, or even to view some other website.
You could achieve this by just opening a regular new browser window, but this has two major issues:

1. You have to handle sharing of state information between the two windows.
2. The additional app window doesn't always stay on top, and can therefore get hidden by other windows.

The Picture-in-Picture API for `<video>` solves these problems, managing most of the complexity of placing a single `<video>` element into a separate always-on-top window.

### Adding controls

If media action handlers have been set via the [Media Session API](https://developer.mozilla.org/en-US/docs/Web/API/Media_Session_API), then appropriate controls for those actions will be added by the browser to the picture-in-picture overlay. For example, if a `"nexttrack"` action has been set, then a skip button might be displayed in the picture-in-picture view. There is no support for adding custom HTML buttons or controls.

### Controlling styling

The `:picture-in-picture` [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [pseudo-class](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-classes) matches the video element currently in picture-in-picture mode, allowing you to configure your stylesheets to automatically adjust the size, style, or layout of content when a video switches back and forth between picture-in-picture and traditional presentation modes.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Picture-in-Picture_API. Licence: CC BY-SA 2.5, code examples CC0.
