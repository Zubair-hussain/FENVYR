# Extending: Writing a custom event loop

`asyncio.AbstractEventLoop` declares a large number of methods,
see `asyncio-event-loop-methods` for the full list, and
implementing all of them from scratch is a lot of work. An event loop
can get the implementation of many of them by inheriting from
`asyncio.BaseEventLoop`. In turn, the subclass has to implement a
number of *private* methods which are declared but not implemented in
`asyncio.BaseEventLoop`.

For example, `loop.create_connection` checks its arguments,
resolves the address and then calls `_make_socket_transport()`, which
the subclass has to implement.

Since these methods are private, their names, signatures and the way
they are called by `asyncio.BaseEventLoop` are implementation
details of asyncio, which can change in a new Python version.

A subclass of `asyncio.BaseEventLoop` should implement the
following private methods:

**`BaseEventLoop._make_socket_transport(sock, protocol, waiter=None, *, \`**

                                                 extra=None, server=None, context=None)

   Create and return a transport for the connected socket *sock* which
   uses *protocol*. It is called by methods such as
   `loop.create_connection`.

   If *waiter* is not `None`, it is a future whose result should be set
   to `None` once the transport is ready, that is after
   `protocol.connection_made()` has
   been called. *extra* is a dictionary of the information returned by
   `BaseTransport.get_extra_info`, *server* is the
   `Server` the connection belongs to, and *context* is the
   `contextvars.Context` in which the protocol callbacks should
   be called.

**`BaseEventLoop._make_ssl_transport(rawsock, protocol, sslcontext, waiter=None, \`**

                *, server_side=False, server_hostname=None, \
                extra=None, server=None, \
                ssl_handshake_timeout=None, ssl_shutdown_timeout=None, \
                call_connection_made=True, context=None)

   Create and return a TLS transport on top of the connected socket
   *rawsock*. It is called instead of `_make_socket_transport` when
   the connection uses TLS. The other arguments have the same meaning as
   in `_make_socket_transport` and `loop.create_connection`.

**`BaseEventLoop._make_datagram_transport(sock, protocol, address=None, \`**

                                                   waiter=None, extra=None)

   Create and return a datagram transport for the socket *sock*, where
   *address* is the remote address if there is one. It is called by
   `loop.create_datagram_endpoint`.

**`BaseEventLoop._make_read_pipe_transport(pipe, protocol, waiter=None, extra=None)`**

            BaseEventLoop._make_write_pipe_transport(pipe, protocol, waiter=None, extra=None)

   Create and return a transport for the read or write end of a pipe.
   They are called by `loop.connect_read_pipe` and
   `loop.connect_write_pipe`.

**`BaseEventLoop._make_subprocess_transport(protocol, args, shell, \`**

                stdin, stdout, stderr, bufsize, extra=None, **kwargs)

   Start a subprocess and return a transport for it. It is called by
   `loop.subprocess_exec` and `loop.subprocess_shell`.

**`BaseEventLoop._write_to_self()`**

   Wake up the event loop if it is blocked waiting for events. It is
   called by `loop.call_soon_threadsafe`, so it can be called from
   another thread or from a signal handler.

**`BaseEventLoop._process_events(event_list)`**

   Process the events which are ready. In each iteration,
   `asyncio.BaseEventLoop` calls `self._selector.select(timeout)`
   and passes the returned value to this method. Hence a subclass should
   also set the `_selector` attribute to an object with a
   `select(timeout)` method, which waits for events for at most
   *timeout* seconds, or without a time limit if *timeout* is `None`.

The following private methods are optional. By default they raise
`SendfileNotAvailableError`, in which case
`loop.sock_sendfile` and `loop.sendfile` fall back to reading
and sending the file in chunks, unless their *fallback* argument is false:

**`BaseEventLoop._sock_sendfile_native(sock, file, offset, count)`**

            BaseEventLoop._sendfile_native(transp, file, offset, count)

   Send *file* over the socket *sock* or the transport *transp* using a
   platform-specific system call, and return the number of bytes sent.

Since `asyncio.get_running_loop` relies on the running event loop
being set for the current thread, an event loop which does not inherit
from `asyncio.BaseEventLoop` should call the following function
when it starts and stops running. `asyncio.BaseEventLoop` does
this in `loop.run_forever`.

**`_set_running_loop(loop)`**

   Set *loop* as the running event loop of the current thread, or reset
   it if *loop* is `None`. This is what makes
   `asyncio.get_running_loop` return the event loop.

**`_get_running_loop()`**

   Return the running event loop of the current thread, or `None` if
   there is none. Unlike `asyncio.get_running_loop`, it does not
   raise an exception.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-extending.html. Licence: PSF License 2, examples 0BSD.
