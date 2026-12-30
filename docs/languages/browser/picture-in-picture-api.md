# Picture-in-Picture API

The **Picture-in-Picture API** enables websites to create a floating, always-on-top video window.
This allows users to continue consuming media while they interact with other sites or applications on their device.

> [!NOTE]
> You can run code when the always-on-top window is programmatically opened, using the `enterpictureinpicture` event. However, this event isn't fired when the browser itself (rather than your code) triggers moving content into the always-on-top window. This can occur, for example, due to the content being occluded, by the displayed tab being switched, or by the user selecting a "picture-in-picture" option from a video's context menu or the browser chrome.
>
> To run code in response to such actions, set up a media session action handler using `MediaSession.setActionHandler()` with a `type` of `enterpictureinpicture`.

> [!NOTE]
> The [Document Picture-in-Picture API](https://developer.mozilla.org/en-US/docs/Web/API/Document_Picture-in-Picture_API) extends the Picture-in-Picture API to allow the always-on-top window to be populated with _any_ arbitrary HTML content, not just a video.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Picture-in-Picture_API. Licence: CC BY-SA 2.5, code examples CC0.
