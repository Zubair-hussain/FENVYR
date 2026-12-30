# Synchronization Primitives: Event

**`Event()`**

   An event object.  Not thread-safe.

   An asyncio event can be used to notify multiple asyncio tasks
   that some event has happened.

   An Event object manages an internal flag that can be set to *true*
   with the `Event.set` method and reset to *false* with the
   `clear` method.  The `Event.wait` method blocks until the
   flag is set to *true*.  The flag is set to *false* initially.

   Changed in version 3.10
      Removed the *loop* parameter.

   Example:

```python
async def waiter(event):
    print('waiting for it ...')
    await event.wait()
    print('... got it!')

async def main():
    # Create an Event object.
    event = asyncio.Event()

    # Spawn a Task to wait until 'event' is set.
    waiter_task = asyncio.create_task(waiter(event))

    # Sleep for 1 second and set the event.
    await asyncio.sleep(1)
    event.set()

    # Wait until the waiter task is finished.
    await waiter_task

asyncio.run(main())
```

   **`wait()`**

      Wait until the event is set.

      If the event is set, return `True` immediately.
      Otherwise block until another task calls `Event.set`.

   **`set()`**

      Set the event.

      All tasks waiting for event to be set will be immediately
      awakened.

   **`clear()`**

      Clear (unset) the event.

      Subsequent tasks awaiting on `Event.wait` will now block until the
      `Event.set` method is called again.

   **`is_set()`**

      Return `True` if the event is set.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-sync.html. Licence: PSF License 2, examples 0BSD.
