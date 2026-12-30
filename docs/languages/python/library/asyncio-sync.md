# Synchronization Primitives

**Source code:** `Lib/asyncio/locks.py`

-----------------------------------------------

asyncio synchronization primitives are designed to be similar to
those of the `threading` module with two important caveats:

* asyncio primitives are not thread-safe, therefore they should not
  be used for OS thread synchronization (use `threading` for
  that);

* methods of these synchronization primitives do not accept the *timeout*
  argument; use `asyncio.timeout` to perform operations with
  timeouts.

asyncio has the following basic synchronization primitives:

* `Lock`
* `Event`
* `Condition`
* `Semaphore`
* `BoundedSemaphore`
* `Barrier`

---------

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-sync.html. Licence: PSF License 2, examples 0BSD.
