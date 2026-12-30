# Event loop: Server objects

Server objects are created by `loop.create_server`,
`loop.create_unix_server`, `start_server`,
and `start_unix_server` functions.

Do not instantiate the `Server` class directly.

**`Server`**

   *Server* objects are asynchronous context managers.  When used in an
   `async with` statement, it's guaranteed that the Server object is
   closed and not accepting new connections when the `async with`
   statement is completed:

```python
srv = await loop.create_server(...)

async with srv:
    # some code

# At this point, srv is closed and no longer accepts new connections.
```

   Changed in version 3.7
      Server object is an asynchronous context manager since Python 3.7.

   Changed in version 3.11
      This class was exposed publicly as `asyncio.Server` in Python 3.9.11, 3.10.3 and 3.11.

   **`close()`**

      Stop serving: close listening sockets, after which the
      `sockets` attribute is empty.

      The sockets that represent existing incoming client connections
      are left open.

      The server is closed asynchronously; use the `wait_closed`
      coroutine to wait until the server is closed (and no more
      connections are active).

   **`close_clients()`**

      Close all existing incoming client connections.

      Calls `asyncio.BaseTransport.close` on all associated
      transports.

      `close` should be called before `close_clients` when
      closing the server to avoid races with new clients connecting.

      New in version 3.13

   **`abort_clients()`**

      Close all existing incoming client connections immediately,
      without waiting for pending operations to complete.

      Calls `asyncio.WriteTransport.abort` on all associated
      transports.

      `close` should be called before `abort_clients` when
      closing the server to avoid races with new clients connecting.

      New in version 3.13

   **`get_loop()`**

      Return the event loop associated with the server object.

      New in version 3.7

   **`start_serving()`**

      Start accepting connections.

      This method is idempotent, so it can be called when
      the server is already serving.

      The *start_serving* keyword-only parameter to
      `loop.create_server` and
      `asyncio.start_server` allows creating a Server object
      that is not accepting connections initially.  In this case
      `Server.start_serving()`, or `Server.serve_forever` can be used
      to make the Server start accepting connections.

      New in version 3.7

   **`serve_forever()`**

      Start accepting connections until the coroutine is cancelled.
      Cancellation of `serve_forever` task causes the server
      to be closed.

      This method can be called if the server is already accepting
      connections.  Only one `serve_forever` task can exist per
      one *Server* object.

      Example:

```python
async def client_connected(reader, writer):
    # Communicate with the client with
    # reader/writer streams.  For example:
    await reader.readline()

async def main(host, port):
    srv = await asyncio.start_server(
        client_connected, host, port)
    await srv.serve_forever()

asyncio.run(main('127.0.0.1', 0))
```

      New in version 3.7

   **`is_serving()`**

      Return `True` if the server is accepting new connections.

      New in version 3.7

   **`wait_closed()`**

      Wait until the `close` method completes and all active
      connections have finished.

      Changed in version 3.12
         `wait_closed()` now waits until the server is closed and
         all active connections have finished.  Previously, it returned
         immediately if the server was already closed, even if
         connections were still active.

   **`sockets`**

      Tuple of socket-like objects, `asyncio.trsock.TransportSocket`, which
      the server is listening on.  It is empty if the server is closed.

      Changed in version 3.7
         Prior to Python 3.7 `Server.sockets` used to return an
         internal list of server sockets directly.  In 3.7 a copy
         of that list is returned.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-eventloop.html. Licence: PSF License 2, examples 0BSD.
