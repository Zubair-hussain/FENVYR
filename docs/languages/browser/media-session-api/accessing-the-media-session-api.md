# Media Session API: Accessing the Media Session API

The primary interface for the Media Session API is the `MediaSession` interface. Rather than creating your own `MediaSession` instance, you access the API using the `navigator.mediaSession` property. For example, to set the current state of the media session to `playing`:

```js
navigator.mediaSession.playbackState = "playing";
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Media_Session_API. Licence: CC BY-SA 2.5, code examples CC0.
