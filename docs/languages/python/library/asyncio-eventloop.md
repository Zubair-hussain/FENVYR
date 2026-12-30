# Event loop

**Source code:** `Lib/asyncio/events.py`,
`Lib/asyncio/base_events.py`

------------------------------------

The event loop is the core of every asyncio application.
Event loops run asynchronous tasks and callbacks, perform network
IO operations, and run subprocesses.

Application developers should typically use the high-level asyncio functions,
such as `asyncio.run`, and should rarely need to reference the loop
object or call its methods.  This section is intended mostly for authors
of lower-level code, libraries, and frameworks, who need finer control over
the event loop behavior.

The following low-level functions can be used to get, set, or create
an event loop:

**`get_running_loop()`**

   Return the running event loop in the current OS thread.

   Raise a `RuntimeError` if there is no running event loop.

   This function can only be called from a coroutine or a callback.

   New in version 3.7

**`get_event_loop()`**

   Get the current event loop.

   When called from a coroutine or a callback (e.g. scheduled with
   call_soon or similar API), this function will always return the
   running event loop.

   If there is no running event loop set, the function will return
   the loop set by `set_event_loop`, or raise a `RuntimeError`
   if no loop has been set.

   Because this function has rather complex behavior, using the
   `get_running_loop` function is preferred to `get_event_loop`
   in coroutines and callbacks.

   As noted above, consider using the higher-level `asyncio.run` function,
   instead of using these lower level functions to manually create and close an
   event loop.

   Changed in version 3.14
      Raises a `RuntimeError` if there is no current event loop.
      See `Replacing get_event_loop()`
      for how to update code which relied on the event loop being created
      implicitly.

**`set_event_loop(loop)`**

   Set *loop* as the current event loop for the current OS thread.

**`new_event_loop()`**

   Create and return a new event loop object.

Since Python 3.14, `get_event_loop` no longer implicitly creates
an event loop.  There are a few patterns which relied on that, and most
of them can be replaced with `asyncio.run`.

To run an async function, use `asyncio.run`.

Before:

```python
async def main():
    ...

loop = asyncio.get_event_loop()
try:
    loop.run_until_complete(main())
finally:
    loop.close()
```

After:

```python
async def main():
    ...

asyncio.run(main())
```

To start something, for example a server listening on a socket, and
then run forever, use `asyncio.run` and an `asyncio.Event`.

Before:

```python
def start_server(loop): ...

loop = asyncio.get_event_loop()
try:
    start_server(loop)
    loop.run_forever()
finally:
    loop.close()
```

After:

```python
def start_server(loop): ...

async def main():
    start_server(asyncio.get_running_loop())
    await asyncio.Event().wait()

asyncio.run(main())
```

To run something in an event loop and then run some blocking code
around it, use `asyncio.Runner`.

Before:

```python
async def operation_one(): ...
def blocking_code(): ...
async def operation_two(): ...

loop = asyncio.get_event_loop()
try:
    loop.run_until_complete(operation_one())
    blocking_code()
    loop.run_until_complete(operation_two())
finally:
    loop.close()
```

After:

```python
async def operation_one(): ...
def blocking_code(): ...
async def operation_two(): ...

with asyncio.Runner() as runner:
    runner.run(operation_one())
    blocking_code()
    runner.run(operation_two())
```

This documentation page contains the following sections:

* The Event Loop Methods section is the reference documentation of
  the event loop APIs;

* The Callback Handles section documents the `Handle` and
  `TimerHandle` instances which are returned from scheduling
  methods such as `loop.call_soon` and `loop.call_later`;

* The Server Objects section documents types returned from
  event loop methods like `loop.create_server`;

* The Event Loop Implementations section documents the
  `SelectorEventLoop` and `ProactorEventLoop` classes;

* The Examples section showcases how to work with some event
  loop APIs.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-eventloop.html. Licence: PSF License 2, examples 0BSD.
