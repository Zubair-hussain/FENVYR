# IDBObjectStore: Instance methods

- `IDBObjectStore.add()`
  - : Returns an `IDBRequest` object and, in a separate thread, creates a [structured clone](https://html.spec.whatwg.org/multipage/common-dom-interfaces.html#structured-clone) of the `value`, and stores the cloned value in the object store. This is for adding new records to an object store.
- `IDBObjectStore.clear()`
  - : Creates and immediately returns an `IDBRequest` object, and clears this object store in a separate thread. This is for deleting all current records out of an object store.
- `IDBObjectStore.count()`
  - : Returns an `IDBRequest` object and, in a separate thread, returns the total number of records that match the provided key or `IDBKeyRange`. If no arguments are provided, it returns the total number of records in the store.
- `IDBObjectStore.createIndex()`
  - : Creates a new index during a version upgrade, returning a new `IDBIndex` object in the connected database.
- `IDBObjectStore.delete()`
  - : Returns an `IDBRequest` object and, in a separate thread, deletes the store object selected by the specified key. This is for deleting individual records out of an object store.
- `IDBObjectStore.deleteIndex()`
  - : Destroys the specified index in the connected database, used during a version upgrade.
- `IDBObjectStore.get()`
  - : Returns an `IDBRequest` object and, in a separate thread, returns the store object store selected by the specified key. This is for retrieving specific records from an object store.
- `IDBObjectStore.getKey()`
  - : Returns an `IDBRequest` object and, in a separate thread, retrieves and returns the record key for the object in the object stored matching the specified parameter.
- `IDBObjectStore.getAll()`
  - : Returns an `IDBRequest` object and, in a separate thread, retrieves all objects in the object store matching the specified parameter or all objects in the store if no parameters are given.
- `IDBObjectStore.getAllKeys()`
  - : Returns an `IDBRequest` object and, in a separate thread, retrieves record keys for all objects in the object store matching the specified parameter or all objects in the store if no parameters are given.
- `IDBObjectStore.getAllRecords()`
  - : Returns an `IDBRequest` object and, in a separate thread, finds all matching records in the object store (including primary keys and values) that correspond to the given key or are in range, if `key` is an `IDBKeyRange`.
- `IDBObjectStore.index()`
  - : Opens an index from this object store after which it can, for example, be used to return a sequence of records sorted by that index using a cursor.
- `IDBObjectStore.openCursor()`
  - : Returns an `IDBRequest` object and, in a separate thread, returns a new `IDBCursorWithValue` object. Used for iterating through an object store by primary key with a cursor.
- `IDBObjectStore.openKeyCursor()`
  - : Returns an `IDBRequest` object and, in a separate thread, returns a new `IDBCursor`. Used for iterating through an object store with a key.
- `IDBObjectStore.put()`
  - : Returns an `IDBRequest` object and, in a separate thread, creates a [structured clone](https://html.spec.whatwg.org/multipage/common-dom-interfaces.html#structured-clone) of the `value`, and stores the cloned value in the object store. This is for updating existing records in an object store when the transaction's mode is `readwrite`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/IDBObjectStore. Licence: CC BY-SA 2.5, code examples CC0.
