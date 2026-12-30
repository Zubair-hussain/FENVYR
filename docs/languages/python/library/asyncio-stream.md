# Streams

**Source code:** `Lib/asyncio/streams.py`

-------------------------------------------------

Streams are high-level async/await-ready primitives to work with
network connections.  Streams allow sending and receiving data without
using callbacks or low-level protocols and transports.

Here is an example of a TCP echo client written using asyncio
streams:

```python
import asyncio

async def tcp_echo_client(message):
    reader, writer = await asyncio.open_connection(
        '127.0.0.1', 8888)

    print(f'Send: {message!r}')
    writer.write(message.encode())
    await writer.drain()

    data = await reader.read(100)
    print(f'Received: {data.decode()!r}')

    print('Close the connection')
    writer.close()
    await writer.wait_closed()

asyncio.run(tcp_echo_client('Hello World!'))
```

See also the Examples section below.

The following top-level asyncio functions can be used to create
and work with streams:

**`open_connection(host=None, port=None, *, \`**

                 limit=65536, ssl=None, family=0, proto=0, \
                 flags=0, sock=None, local_addr=None, \
                 server_hostname=None, ssl_handshake_timeout=None, \
                 ssl_shutdown_timeout=None, \
                 happy_eyeballs_delay=None, interleave=None)

   Establish a network connection and return a pair of
   `(reader, writer)` objects.

   The returned *reader* and *writer* objects are instances of
   `StreamReader` and `StreamWriter` classes.

   *limit* determines the buffer size limit used by the
   returned `StreamReader` instance.  By default the *limit*
   is set to 64 KiB.

   The rest of the arguments are passed directly to
   `loop.create_connection`.

   **Note:**

      The *sock* argument transfers ownership of the socket to the
      `StreamWriter` created. To close the socket, call its
      `asyncio.StreamWriter.close` method.

   Changed in version 3.7
      Added the *ssl_handshake_timeout* parameter.

   Changed in version 3.8
      Added the *happy_eyeballs_delay* and *interleave* parameters.

   Changed in version 3.10
      Removed the *loop* parameter.

   Changed in version 3.11
      Added the *ssl_shutdown_timeout* parameter.

**`start_server(client_connected_cb, host=None, \`**

                 port=None, *, limit=65536, \
                 family=socket.AF_UNSPEC, \
                 flags=socket.AI_PASSIVE, sock=None, \
                 backlog=100, ssl=None, reuse_address=None, \
                 reuse_port=None, keep_alive=None, \
                 ssl_handshake_timeout=None, \
                 ssl_shutdown_timeout=None, start_serving=True)

   Start a socket server.

   The *client_connected_cb* callback is called whenever a new client
   connection is established.  It receives a `(reader, writer)` pair
   as two arguments, instances of the `StreamReader` and
   `StreamWriter` classes.

   *client_connected_cb* can be a plain callable or a
   `coroutine function`; if it is a coroutine function,
   it will be automatically scheduled as a `Task`.

   *limit* determines the buffer size limit used by the
   returned `StreamReader` instance.  By default the *limit*
   is set to 64 KiB.

   The rest of the arguments are passed directly to
   `loop.create_server`.

   **Note:**

      The *sock* argument transfers ownership of the socket to the
      server created. To close the socket, call the server's
      `asyncio.Server.close` method.

   Changed in version 3.7
      Added the *ssl_handshake_timeout* and *start_serving* parameters.

   Changed in version 3.10
      Removed the *loop* parameter.

   Changed in version 3.11
      Added the *ssl_shutdown_timeout* parameter.

   Changed in version 3.13
      Added the *keep_alive* parameter.

**`open_unix_connection(path=None, *, limit=65536, \`**

               ssl=None, sock=None, server_hostname=None, \
               ssl_handshake_timeout=None, ssl_shutdown_timeout=None)

   Establish a Unix socket connection and return a pair of
   `(reader, writer)`.

   Similar to `open_connection` but operates on Unix sockets.

   See also the documentation of `loop.create_unix_connection`.

   **Note:**

      The *sock* argument transfers ownership of the socket to the
      `StreamWriter` created. To close the socket, call its
      `asyncio.StreamWriter.close` method.

   Changed in version 3.7
      Added the *ssl_handshake_timeout* parameter.
      The *path* parameter can now be a `path-like object`

   Changed in version 3.10
      Removed the *loop* parameter.

   Changed in version 3.11
      Added the *ssl_shutdown_timeout* parameter.

**`start_unix_server(client_connected_cb, path=None, \`**

                 *, limit=65536, sock=None, backlog=100, ssl=None, \
                 ssl_handshake_timeout=None, \
                 ssl_shutdown_timeout=None, start_serving=True, \
                 cleanup_socket=True, mode=None)

   Start a Unix socket server.

   Similar to `start_server` but works with Unix sockets.

   If *cleanup_socket* is true then the Unix socket will automatically
   be removed from the filesystem when the server is closed, unless the
   socket has been replaced after the server has been created.

   If *mode* is not `None`, the permissions of the Unix socket file
   are set to *mode* before the server starts accepting connections.

   See also the documentation of `loop.create_unix_server`.

   **Note:**

      The *sock* argument transfers ownership of the socket to the
      server created. To close the socket, call the server's
      `asyncio.Server.close` method.

   Changed in version 3.7
      Added the *ssl_handshake_timeout* and *start_serving* parameters.
      The *path* parameter can now be a `path-like object`.

   Changed in version 3.10
      Removed the *loop* parameter.

   Changed in version 3.11
      Added the *ssl_shutdown_timeout* parameter.

   Changed in version 3.13
      Added the *cleanup_socket* parameter.

   Changed in version 3.16
      Added the *mode* parameter.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-stream.html. Licence: PSF License 2, examples 0BSD.
