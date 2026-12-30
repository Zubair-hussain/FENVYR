# mmap --- Memory-mapped file support: MS_* constants

**`MS_SYNC`**

          MS_ASYNC
          MS_INVALIDATE

    These flags control the synchronization behavior for `mmap.flush`:

    * `MS_SYNC` - Synchronous flush: writes are scheduled and the call
      blocks until they are physically written to storage.
    * `MS_ASYNC` - Asynchronous flush: writes are scheduled but the call
      returns immediately without waiting for completion.
    * `MS_INVALIDATE` - Invalidate cached data: invalidates other mappings
      of the same file so they can see the changes.

    New in version 3.15

---
Source: Python documentation, https://docs.python.org/3/library/mmap.html. Licence: PSF License 2, examples 0BSD.
