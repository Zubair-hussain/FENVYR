# Event loop: Event loop implementations

asyncio ships with two different event loop implementations:
`SelectorEventLoop` and `ProactorEventLoop`.

By default asyncio is configured to use `EventLoop`.

**`SelectorEventLoop`**

   A subclass of `AbstractEventLoop` based on the
   `selectors` module.

   Uses the most efficient *selector* available for the given
   platform.  It is also possible to manually configure the
   exact selector implementation to be used:

```python
import asyncio
import selectors

async def main():
   ...

loop_factory = lambda: asyncio.SelectorEventLoop(selectors.SelectSelector())
asyncio.run(main(), loop_factory=loop_factory)
```

**`ProactorEventLoop`**

   A subclass of `AbstractEventLoop` for Windows that uses "I/O Completion Ports" (IOCP).

   **See also:**

      [MSDN documentation on I/O Completion Ports](https://learn.microsoft.com/windows/win32/fileio/i-o-completion-ports).

**`EventLoop`**

    An alias to the most efficient available subclass of `AbstractEventLoop` for the given
    platform.

    It is an alias to `SelectorEventLoop` on Unix and `ProactorEventLoop` on Windows.

   New in version 3.13

**`AbstractEventLoop`**

   Abstract base class for asyncio-compliant event loops.

   The `asyncio-event-loop-methods` section lists all
   methods that an alternative implementation of `AbstractEventLoop`
   should have defined.

**`BaseEventLoop`**

   A base class that partially implements `AbstractEventLoop`
   to simplify writing custom event loops.

   It provides default implementations of many `AbstractEventLoop`
   methods, so subclasses have fewer methods to implement themselves.
   In return, a subclass is expected to implement a number of internal,
   protected methods.
   See `writing_custom_event_loop` for more information.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-eventloop.html. Licence: PSF License 2, examples 0BSD.
