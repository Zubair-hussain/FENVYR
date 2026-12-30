# Synchronization Primitives: BoundedSemaphore

**`BoundedSemaphore(value=1)`**

   A bounded semaphore object.  Not thread-safe.

   Bounded Semaphore is a version of `Semaphore` that raises
   a `ValueError` in `Semaphore.release` if it
   increases the internal counter above the initial *value*.

   Changed in version 3.10
      Removed the *loop* parameter.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-sync.html. Licence: PSF License 2, examples 0BSD.
