# Platform Support

The `asyncio` module is designed to be portable,
but some platforms have subtle differences and limitations
due to the platforms' underlying architecture and capabilities.

## All Platforms

* `loop.add_reader` and `loop.add_writer`
  cannot be used to monitor file I/O.

* `loop.connect_read_pipe` and `loop.connect_write_pipe`
  cannot be used with regular files.  See `Supported pipe objects` for the objects that are accepted on each
  platform.

## Windows

**Source code:** `Lib/asyncio/proactor_events.py`,
`Lib/asyncio/windows_events.py`,
`Lib/asyncio/windows_utils.py`

--------------------------------------

Changed in version 3.8

   On Windows, `ProactorEventLoop` is now the default event loop.

All event loops on Windows do not support the following methods:

* `loop.create_unix_connection` and
  `loop.create_unix_server` are not supported.
  The `socket.AF_UNIX` socket family is specific to Unix.

* `loop.add_signal_handler` and
  `loop.remove_signal_handler` are not supported.

`SelectorEventLoop` has the following limitations:

* `selectors.SelectSelector` is used to wait on socket events:
  it supports sockets and is limited to 512 sockets.

* `loop.add_reader` and `loop.add_writer` only accept
  socket handles (e.g. pipe file descriptors are not supported).

* Pipes are not supported, so the `loop.connect_read_pipe`
  and `loop.connect_write_pipe` methods are not implemented.

* `Subprocesses` are not supported, i.e.
  `loop.subprocess_exec` and `loop.subprocess_shell`
  methods are not implemented.

`ProactorEventLoop` has the following limitations:

* `loop.add_reader` and `loop.add_writer` only accept
  socket handles (e.g. pipe file descriptors are not supported).

  Changed in version next

     These methods are now supported.  Previously they raised
     `NotImplementedError`.

* `loop.connect_read_pipe` and `loop.connect_write_pipe` only
  accept a handle opened for overlapped I/O.
  See `Supported pipe objects` for which objects are supported.

### Subprocess Support on Windows

On Windows, the default event loop `ProactorEventLoop` supports
subprocesses, whereas `SelectorEventLoop` does not.

## macOS

Modern macOS versions are fully supported.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-platforms.html. Licence: PSF License 2, examples 0BSD.
