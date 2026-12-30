# Writing WebSocket client applications: Listening for errors

If an error occurs while the connection is being established or at any time after it is established, the `error` event will be fired.

Our application doesn't do anything special on error, but we do log it:

```js
websocket.addEventListener("error", (e) => {
  log(`ERROR`);
});
```

On an error, the connection is closed and the `close` event will be fired.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebSockets_API/Writing_WebSocket_client_applications. Licence: CC BY-SA 2.5, code examples CC0.
