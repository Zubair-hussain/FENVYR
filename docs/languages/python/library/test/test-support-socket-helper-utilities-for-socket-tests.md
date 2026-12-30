# test --- Regression tests package for Python: test.support.socket_helper --- Utilities for socket tests

**`test.support.socket_helper`**

The `test.support.socket_helper` module provides support for socket tests.

New in version 3.9

**`IPV6_ENABLED`**

    Set to `True` if IPv6 is enabled on this host, `False` otherwise.

**`find_unused_port(family=socket.AF_INET, socktype=socket.SOCK_STREAM)`**

   Returns an unused port that should be suitable for binding.  This is
   achieved by creating a temporary socket with the same family and type as
   the `sock` parameter (default is `socket.AF_INET`,
   `socket.SOCK_STREAM`),
   and binding it to the specified host address (defaults to `0.0.0.0`)
   with the port set to 0, eliciting an unused ephemeral port from the OS.
   The temporary socket is then closed and deleted, and the ephemeral port is
   returned.

   Either this method or `bind_port` should be used for any tests
   where a server socket needs to be bound to a particular port for the
   duration of the test.
   Which one to use depends on whether the calling code is creating a Python
   socket, or if an unused port needs to be provided in a constructor
   or passed to an external program (i.e. the `-accept` argument to
   openssl's s_server mode).  Always prefer `bind_port` over
   `find_unused_port` where possible.  Using a hard coded port is
   discouraged since it can make multiple instances of the test impossible to
   run simultaneously, which is a problem for buildbots.

**`bind_port(sock, host=HOST)`**

   Bind the socket to a free port and return the port number.  Relies on
   ephemeral ports in order to ensure we are using an unbound port.  This is
   important as many tests may be running simultaneously, especially in a
   buildbot environment.  This method raises an exception if the
   `sock.family` is `socket.AF_INET` and `sock.type` is
   `socket.SOCK_STREAM`, and the socket has
   `socket.SO_REUSEADDR` or `socket.SO_REUSEPORT` set on it.
   Tests should never set these socket options for TCP/IP sockets.
   The only case for setting these options is testing multicasting via
   multiple UDP sockets.

   Additionally, if the `socket.SO_EXCLUSIVEADDRUSE` socket option is
   available (i.e. on Windows), it will be set on the socket.  This will
   prevent anyone else from binding to our host/port for the duration of the
   test.

**`bind_unix_socket(sock, addr)`**

   Bind a Unix socket, raising `unittest.SkipTest` if
   `PermissionError` is raised.

**`skip_unless_bind_unix_socket`**

   A decorator for running tests that require a functional `bind()` for Unix
   sockets.

**`transient_internet(resource_name, *, timeout=30.0, errnos=())`**

   A context manager that raises `test.support.ResourceDenied` when
   various issues with the internet connection manifest themselves as
   exceptions.

---
Source: Python documentation, https://docs.python.org/3/library/test.html. Licence: PSF License 2, examples 0BSD.
