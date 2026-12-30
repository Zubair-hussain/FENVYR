# Low-level API Index: Protocols

Protocol classes can implement the following **callback methods**:

    :class: full-width-table

    * - `callback` `connection_made()`
      - Called when a connection is made.

    * - `callback` `connection_lost()`
      - Called when the connection is lost or closed.

    * - `callback` `pause_writing()`
      - Called when the transport's buffer goes over the high water mark.

    * - `callback` `resume_writing()`
      - Called when the transport's buffer drains below the low water mark.

    :class: full-width-table

    * - `callback` `data_received()`
      - Called when some data is received.

    * - `callback` `eof_received()`
      - Called when an EOF is received.

    :class: full-width-table

    * - `callback` `get_buffer()`
      - Called to allocate a new receive buffer.

    * - `callback` `buffer_updated()`
      - Called when the buffer was updated with the received data.

    * - `callback` `eof_received()`
      - Called when an EOF is received.

    :class: full-width-table

    * - `callback` `datagram_received()`
      - Called when a datagram is received.

    * - `callback` `error_received()`
      - Called when a previous send or receive operation raises an
        `OSError`.

    :class: full-width-table

    * - `callback` `SubprocessProtocol.pipe_data_received`
      - Called when the child process writes data into its
        *stdout* or *stderr* pipe.

    * - `callback` `SubprocessProtocol.pipe_connection_lost`
      - Called when one of the pipes communicating with
        the child process is closed.

    * - `callback` `process_exited()`
      - Called when the child process has exited. It can be called before
        `SubprocessProtocol.pipe_data_received` and
        `SubprocessProtocol.pipe_connection_lost` methods.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-llapi-index.html. Licence: PSF License 2, examples 0BSD.
