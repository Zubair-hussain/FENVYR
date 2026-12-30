# logging.handlers --- Logging handlers: DatagramHandler

The `DatagramHandler` class, located in the `logging.handlers`
module, inherits from `SocketHandler` to support sending logging messages
over UDP sockets.

**`DatagramHandler(host, port)`**

   Returns a new instance of the `DatagramHandler` class intended to
   communicate with a remote machine whose address is given by *host* and *port*.

   **Note:** As UDP is not a streaming protocol, there is no persistent connection
      between an instance of this handler and *host*. For this reason, when using a
      network socket, a DNS lookup might have to be made each time an event is
      logged, which can introduce some latency into the system. If this affects you,
      you can do a lookup yourself and initialize this handler using the looked-up IP
      address rather than the hostname.

   Changed in version 3.4
      If `port` is specified as `None`, a Unix domain socket is created
      using the value in `host` - otherwise, a UDP socket is created.

   **`emit()`**

      Pickles the record's attribute dictionary and writes it to the socket in
      binary format. If there is an error with the socket, silently drops the
      packet. To unpickle the record at the receiving end into a
      `logging.LogRecord`, use the `logging.makeLogRecord`
      function.

   **`makeSocket()`**

      The factory method of `SocketHandler` is here overridden to create
      a UDP socket (`socket.SOCK_DGRAM`).

   **`send(s)`**

      Send a pickled byte-string to a socket. The format of the sent byte-string
      is as described in the documentation for `SocketHandler.makePickle`.

---
Source: Python documentation, https://docs.python.org/3/library/logging.handlers.html. Licence: PSF License 2, examples 0BSD.
