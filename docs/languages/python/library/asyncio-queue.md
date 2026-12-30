# Queues

**Source code:** `Lib/asyncio/queues.py`

------------------------------------------------

asyncio queues are designed to be similar to classes of the
`queue` module.  Although asyncio queues are not thread-safe,
they are designed to be used specifically in async/await code.

Note that methods of asyncio queues don't have a *timeout* parameter;
use `asyncio.timeout` to do queue operations with a timeout.

See also the Examples section below.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-queue.html. Licence: PSF License 2, examples 0BSD.
