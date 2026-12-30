# Window: indexedDB property

The **`indexedDB`** read-only property of the `Window` interface provides a mechanism for applications to
asynchronously access the capabilities of indexed databases.

## Value

An `IDBFactory` object.

## Examples

The following code creates a request for a database to be opened asynchronously, after
which the database is opened when the request's `onsuccess` handler is fired:

```js
let db;
function openDB() {
  const DBOpenRequest = window.indexedDB.open("toDoList");
  DBOpenRequest.onsuccess = (e) => {
    db = DBOpenRequest.result;
  };
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/indexedDB. Licence: CC BY-SA 2.5, code examples CC0.
