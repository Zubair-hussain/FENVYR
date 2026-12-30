# Worker threads: worker_threads.locks

> Stability: 1 - Experimental

* {LockManager}

An instance of a [`LockManager`][LockManager] that can be used to coordinate
access to resources that may be shared across multiple threads within the same
process. The API mirrors the semantics of the
[browser `LockManager`][]

### Class: `Lock`

The `Lock` interface provides information about a lock that has been granted via
[`locks.request()`][locks.request()]

#### `lock.name`

* {string}

The name of the lock.

#### `lock.mode`

* {string}

The mode of the lock. Either `shared` or `exclusive`.

### Class: `LockManager`

The `LockManager` interface provides methods for requesting and introspecting
locks. To obtain a `LockManager` instance use

```mjs
import { locks } from 'node:worker_threads';
```

```cjs
const { locks } = require('node:worker_threads');
```

This implementation matches the [browser `LockManager`][] API.

#### `locks.request(name[, options], callback)`

* `name` {string}
* `options` {Object}
  * `mode` {string} Either `'exclusive'` or `'shared'`. **Default:** `'exclusive'`.
  * `ifAvailable` {boolean} If `true`, the request will only be granted if the
    lock is not already held. If it cannot be granted, `callback` will be
    invoked with `null` instead of a `Lock` instance. **Default:** `false`.
  * `steal` {boolean} If `true`, any existing locks with the same name are
    released and the request is granted immediately, pre-empting any queued
    requests. **Default:** `false`.
  * `signal` {AbortSignal} that can be used to abort a
    pending (but not yet granted) lock request.
* `callback` {Function} Invoked once the lock is granted (or without waiting,
  with `null`, if `ifAvailable` is `true` and the lock is unavailable). It is
  never invoked before `locks.request()` returns. The lock is released
  automatically when the function returns, or—if the function returns a promise
  or another thenable—when that settles.
* Returns: {Promise} Resolves once the lock has been released.

A pending lock request keeps its environment alive, including the main thread.
It stops doing so when the request is granted or canceled with `signal`. If a
request waits for a lock held by the same environment and the holder cannot
release it, the process can remain running indefinitely.

The `callback` has the same [`AsyncLocalStorage`][] stores as the call to
`locks.request()`, no matter which code released the lock.

```mjs
import { locks } from 'node:worker_threads';

await locks.request('my_resource', async (lock) => {
  // The lock has been acquired.
});
// The lock has been released here.
```

```cjs
const { locks } = require('node:worker_threads');

locks.request('my_resource', async (lock) => {
  // The lock has been acquired.
}).then(() => {
  // The lock has been released here.
});
```

#### `locks.query()`

* Returns: {Promise}

Resolves with a `LockManagerSnapshot` describing the currently held and pending
locks for the current process, including those of other threads. It has two
arrays:

* `held` {Object\[]} The locks that are held, in the order in which they were
  granted.
* `pending` {Object\[]} The requests that wait for a lock, in the order in which
  they were made.

Each lock or request has these properties:

* `name` {string}
* `mode` {string} Either `'exclusive'` or `'shared'`.
* `clientId` {string} Identifies the thread that made the request, as
  `` `node-${process.pid}-${threadId}` ``.

```mjs
import { locks } from 'node:worker_threads';

const snapshot = await locks.query();
for (const lock of snapshot.held) {
  console.log(`held lock: name ${lock.name}, mode ${lock.mode}`);
}
for (const pending of snapshot.pending) {
  console.log(`pending lock: name ${pending.name}, mode ${pending.mode}`);
}
```

```cjs
const { locks } = require('node:worker_threads');

locks.query().then((snapshot) => {
  for (const lock of snapshot.held) {
    console.log(`held lock: name ${lock.name}, mode ${lock.mode}`);
  }
  for (const pending of snapshot.pending) {
    console.log(`pending lock: name ${pending.name}, mode ${pending.mode}`);
  }
});
```

---
Source: Node.js documentation, https://nodejs.org/api/worker_threads.html. Licence: MIT.
