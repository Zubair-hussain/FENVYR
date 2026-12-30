# Worker threads: worker_threads.threadId

* Type: {integer}

An integer identifier for the current thread. On the corresponding worker object
(if there is any), it is available as [`worker.threadId`][].
This value is unique for each [`Worker`][] instance inside a single process.

---
Source: Node.js documentation, https://nodejs.org/api/worker_threads.html. Licence: MIT.
