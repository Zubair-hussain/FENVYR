# socketserver --- A framework for network servers: Request Handler Objects

**`BaseRequestHandler`**

   This is the superclass of all request handler objects.  It defines
   the interface, given below.  A concrete request handler subclass must
   define a new `handle` method, and can override any of
   the other methods.  A new instance of the subclass is created for each
   request.

   **`setup()`**

      Called before the `handle` method to perform any initialization actions
      required.  The default implementation does nothing.

   **`handle()`**

      This function must do all the work required to service a request.  The
      default implementation does nothing.  Several instance attributes are
      available to it; the request is available as `request`; the client
      address as `client_address`; and the server instance as
      `server`, in case it needs access to per-server information.

      The type of `request` is different for datagram or stream
      services.  For stream services, `request` is a socket object; for
      datagram services, `request` is a pair of string and socket.

   **`finish()`**

      Called after the `handle` method to perform any clean-up actions
      required.  The default implementation does nothing.  If `setup`
      raises an exception, this function will not be called.

   **`request`**

      The *new* `socket.socket` object
      to be used to communicate with the client.

   **`client_address`**

      Client address returned by `BaseServer.get_request`.

   **`server`**

      `BaseServer` object used for handling the request.

**`StreamRequestHandler`**

           DatagramRequestHandler

   These `BaseRequestHandler` subclasses override the
   `BaseRequestHandler.setup` and `BaseRequestHandler.finish`
   methods, and provide `rfile` and `wfile` attributes.

   **`rfile`**

      A file object from which receives the request is read.
      Support the `io.BufferedIOBase` readable interface.

   **`wfile`**

      A file object to which the reply is written.
      Support the `io.BufferedIOBase` writable interface

   Changed in version 3.6
      `wfile` also supports the
      `io.BufferedIOBase` writable interface.

---
Source: Python documentation, https://docs.python.org/3/library/socketserver.html. Licence: PSF License 2, examples 0BSD.
