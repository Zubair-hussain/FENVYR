# IDBTransaction: Instance methods

Inherits from: `EventTarget`

- `IDBTransaction.abort()`
  - : Rolls back all the changes to objects in the database associated with this transaction. If this transaction has been aborted or completed, this method fires an error event.
- `IDBTransaction.objectStore()`
  - : Returns an `IDBObjectStore` object representing an object store that is part of the scope of this transaction.
- `IDBTransaction.commit()`
  - : For an active transaction, commits the transaction. Note that this doesn't normally _have_ to be called — a transaction will automatically commit when all outstanding requests have been satisfied and no new requests have been made. `commit()` can be used to start the commit process without waiting for events from outstanding requests to be dispatched.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/IDBTransaction. Licence: CC BY-SA 2.5, code examples CC0.
