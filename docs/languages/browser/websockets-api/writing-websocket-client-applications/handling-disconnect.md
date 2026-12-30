# Writing WebSocket client applications: Handling disconnect

When the connection is closed, because either the client or the server closed it or because an error occurred, the `close` event will be fired.

Our application listens for the `close` event and cleans up the interval timer when it is fired:

```js
websocket.addEventListener("close", () => {
  log("DISCONNECTED");
  clearInterval(pingInterval);
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebSockets_API/Writing_WebSocket_client_applications. Licence: CC BY-SA 2.5, code examples CC0.
