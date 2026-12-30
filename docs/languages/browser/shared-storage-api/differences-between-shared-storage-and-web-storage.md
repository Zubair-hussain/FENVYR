# Shared Storage API: Differences between shared storage and web storage

The key difference is that shared storage is intended for use with cross-origin data after storage has been partitioned.

- If you are a publisher and you want to store first-party data that is accessible to only you, use the [`localStorage`](https://developer.mozilla.org/en-US/docs/Web/API/Window/localStorage) version of [web storage](https://developer.mozilla.org/en-US/docs/Web/API/Web_Storage_API).
- If you want data to persist only during a browser session, use [`sessionStorage`](https://developer.mozilla.org/en-US/docs/Web/API/Window/sessionStorage).
- If you are operating as a third-party on another site, and you want to record data from that site to access later on another site, use shared storage.

Another important difference between shared storage and web storage is that reading from shared storage is guarded (writing to storage behaves similarly). With `localStorage` and `sessionStorage`, you can read freely. With shared storage, reading can happen only within a shared storage worklet, and the origin used for reading in the worklet is the same as the browsing context that created it.

Additionally, you cannot extract shared storage data outside of a shared storage worklet, as a tracking protection. You must use one of the output gates to work with your data in shared storage.

Lastly, data in `localStorage` persists until it is manually cleared. `sessionStorage` clears at the end of a browsing session, whereas shared storage data clears 30 days after the last write call.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Shared_Storage_API. Licence: CC BY-SA 2.5, code examples CC0.
