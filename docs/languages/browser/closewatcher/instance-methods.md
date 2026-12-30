# CloseWatcher: Instance methods

_This interface also inherits methods from its parent, `EventTarget`._

- `CloseWatcher.requestClose()`
  - : Fires a `cancel` event and if that event is not canceled with `Event.preventDefault()`, proceeds to fire a `close` event, and then finally deactivates the close watcher as if `destroy()` was called.
- `CloseWatcher.close()`
  - : Immediately fires the `close` event, without firing `cancel` first, and deactivates the close watcher as if `destroy()` was called.
- `CloseWatcher.destroy()`
  - : Deactivates the close watcher so that it will no longer receive `close` events.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CloseWatcher. Licence: CC BY-SA 2.5, code examples CC0.
