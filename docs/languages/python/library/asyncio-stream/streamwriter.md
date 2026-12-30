# Streams: StreamWriter

**`StreamWriter`**

   Represents a writer object that provides APIs to write data
   to the IO stream.

   It is not recommended to instantiate *StreamWriter* objects
   directly; use `open_connection` and `start_server`
   instead.

   **`write(data)`**

      The method attempts to write the *data* to the underlying socket immediately.
      If that fails, the data is queued in an internal write buffer until it can be
      sent.

      The *data* buffer should be a bytes, bytearray, or C-contiguous one-dimensional
      memoryview object.

      The underlying transport may keep a reference to *data* rather than
      copying it.  Mutable buffers such as a `bytearray` or a
      `memoryview` of one must not be modified until the data has
      been sent;
      attempting to resize a queued `bytearray` may raise
      `BufferError`.

      The method should be used along with the `drain()` method:

```python
stream.write(data)
await stream.drain()
```

   **`writelines(data)`**

      The method writes a list (or any iterable) of bytes to the underlying socket
      immediately.
      If that fails, the data is queued in an internal write buffer until it can be
      sent.

      As with `write`, the underlying transport may keep references to
      the items in *data* rather than copying them, so mutable buffers must
      not be modified until they have been sent.

      The method should be used along with the `drain()` method:

```python
stream.writelines(lines)
await stream.drain()
```

   **`close()`**

      The method closes the stream and the underlying socket.

      The method should be used, though not mandatory,
      along with the `wait_closed()` method:

```python
stream.close()
await stream.wait_closed()
```

   **`can_write_eof()`**

      Return `True` if the underlying transport supports
      the `write_eof` method, `False` otherwise.

   **`write_eof()`**

      Close the write end of the stream after the buffered write
      data is flushed.

   **`transport`**

      Return the underlying asyncio transport.

   **`get_extra_info(name, default=None)`**

      Access optional transport information; see
      `BaseTransport.get_extra_info` for details.

   **`drain()`**

      Wait until it is appropriate to resume writing to the stream.
      Example:

```python
writer.write(data)
await writer.drain()
```

      This is a flow control method that interacts with the underlying
      IO write buffer.  When the size of the buffer reaches
      the high watermark, *drain()* blocks until the size of the
      buffer is drained down to the low watermark and writing can
      be resumed.  When there is nothing to wait for, the `drain`
      returns immediately.

      Because `drain` returns once the write buffer is below the
      low watermark (or immediately if it has not reached the high
      watermark), it does not guarantee that all queued data has been sent.
      Mutable buffers passed to `write` or `writelines` must not
      be reused or modified until the write buffer has completely emptied.

      **Note:**

         When the write buffer is below the high watermark,
         `drain` returns immediately without yielding to
         the event loop.  As a result, code which repeatedly calls
         `write()` followed by `await drain()` may prevent other
         tasks from running.  To prevent blocking behavior, yield
         to the event loop explicitly with `await asyncio.sleep(0)`
         (see `asyncio.sleep`).

   **`start_tls(sslcontext, *, server_hostname=None, \`**

                         ssl_handshake_timeout=None, ssl_shutdown_timeout=None)

      Upgrade an existing stream-based connection to TLS.

      Parameters:

      * *sslcontext*: a configured instance of `ssl.SSLContext`.

      * *server_hostname*: sets or overrides the host name that the target
        server's certificate will be matched against.

      * *ssl_handshake_timeout* is the time in seconds to wait for the TLS
        handshake to complete before aborting the connection.  `60.0` seconds
        if `None` (default).

      * *ssl_shutdown_timeout* is the time in seconds to wait for the SSL shutdown
        to complete before aborting the connection. `30.0` seconds if `None`
        (default).

      New in version 3.11

      Changed in version 3.12
         Added the *ssl_shutdown_timeout* parameter.

      Changed in version 3.16
         Raises a `ValueError` if `sslcontext.check_hostname` is `True`
         and `server_hostname` is not supplied.

   **`is_closing()`**

      Return `True` if the stream is closed or in the process of
      being closed.

      New in version 3.7

   **`wait_closed()`**

      Wait until the stream is closed.

      Should be called after `close` to wait until the underlying
      connection is closed, ensuring that all data has been flushed
      before e.g. exiting the program.

      New in version 3.7

      Changed in version 3.16
         The method no longer raises `BrokenPipeError`,
         `ConnectionResetError` or `ConnectionAbortedError`
         if the connection was closed by the peer.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-stream.html. Licence: PSF License 2, examples 0BSD.
