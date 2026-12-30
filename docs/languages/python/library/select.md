# select --- Waiting for I/O completion

**`select`**

--------------

This module provides access to the `select` and `poll` functions
available in most operating systems, `devpoll` available on
Solaris and derivatives, `epoll` available on Linux 2.5+ and
`kqueue` available on most BSD.
Note that on Windows, it only works for sockets; on other operating systems,
it also works for other file types (in particular, on Unix, it works on pipes).
It cannot be used on regular files to determine whether a file has grown since
it was last read.

**Note:**

   The `selectors` module allows high-level and efficient I/O
   multiplexing, built upon the `select` module primitives. Users are
   encouraged to use the `selectors` module instead, unless they want
   precise control over the OS-level primitives used.

The module defines the following:

**`error`**

   A deprecated alias of `OSError`.

   Changed in version 3.3
      Following `3151`, this class was made an alias of `OSError`.

**`devpoll()`**

   Returns a `/dev/poll`
   polling object; see section `devpoll-objects` below for the
   methods supported by devpoll objects.

   `devpoll` objects are linked to the number of file
   descriptors allowed at the time of instantiation. If your program
   reduces this value, `devpoll` will fail. If your program
   increases this value, `devpoll` may return an
   incomplete list of active file descriptors.

   The new file descriptor is `non-inheritable`.

   New in version 3.3

   Changed in version 3.4
      The new file descriptor is now non-inheritable.

**`epoll(sizehint=-1, flags=0)`**

   Return an edge polling object,
   which can be used as Edge or Level Triggered interface for I/O
   events.

   *sizehint* informs epoll about the expected number of events to be
   registered.  It must be positive, or `-1` to use the default. It is only
   used on older systems where `epoll_create1(2)` is not available;
   otherwise it has no effect (though its value is still checked).

   *flags* is deprecated and completely ignored.  However, when supplied, its
   value must be `0` or `select.EPOLL_CLOEXEC`, otherwise `OSError` is
   raised.

   See the `epoll-objects` section below for the methods supported by
   epolling objects.

   `epoll` objects support the context management protocol: when used in a
   `with` statement, the new file descriptor is automatically closed
   at the end of the block.

   The new file descriptor is `non-inheritable`.

   Changed in version 3.3
      Added the *flags* parameter.

   Changed in version 3.4
      Support for the `with` statement was added.
      The new file descriptor is now non-inheritable.

   Deprecated since version 3.4
      The *flags* parameter.  `select.EPOLL_CLOEXEC` is used by default now.
      Use `os.set_inheritable` to make the file descriptor inheritable.

   Changed in version 3.15

      When CPython is built, this function may be disabled using

**`poll()`**

   Returns a polling object, which
   supports registering and unregistering file descriptors, and then polling them
   for I/O events; see section `poll-objects` below for the methods supported
   by polling objects.

**`kqueue()`**

   Returns a kernel queue object; see section
   `kqueue-objects` below for the methods supported by kqueue objects.

   The new file descriptor is `non-inheritable`.

   Changed in version 3.4
      The new file descriptor is now non-inheritable.

**`kevent(ident, filter=KQ_FILTER_READ, flags=KQ_EV_ADD, fflags=0, data=0, udata=0)`**

   Returns a kernel event object; see section
   `kevent-objects` below for the methods supported by kevent objects.

**`select(rlist, wlist, xlist, timeout=None)`**

   This is a straightforward interface to the Unix `select` system call.
   The first three arguments are iterables of 'waitable objects': either
   integers representing file descriptors or objects with a parameterless method
   named `io.IOBase.fileno` returning such an integer:

   * *rlist*: wait until ready for reading
   * *wlist*: wait until ready for writing
   * *xlist*: wait for an "exceptional condition" (see the manual page for what
     your system considers such a condition)

   Empty iterables are allowed, but acceptance of three empty iterables is
   platform-dependent. (It is known to work on Unix but not on Windows.)  The
   optional *timeout* argument specifies a time-out in seconds; it may be
   a non-integer to specify fractions of seconds.
   When the *timeout* argument is omitted or `None`, the function blocks until
   at least one file descriptor is ready.  A time-out value of zero specifies a
   poll and never blocks.

   The return value is a triple of lists of objects that are ready: subsets of the
   first three arguments.  When the time-out is reached without a file descriptor
   becoming ready, three empty lists are returned.

   Among the acceptable object types in the iterables are Python `file
   objects` (e.g. `sys.stdin`, or objects returned by
   `open` or `os.popen`), socket objects returned by
   `socket.socket`.  You may also define a `wrapper` class yourself,
   as long as it has an appropriate `io.IOBase.fileno` method (that
   really returns a file descriptor, not just a random integer).

   **Note:**

      File objects on Windows are not acceptable, but sockets are.  On Windows,
      the underlying `select` function is provided by the WinSock
      library, and does not handle file descriptors that don't originate from
      WinSock.

   Changed in version 3.5
      The function is now retried with a recomputed timeout when interrupted by
      a signal, except if the signal handler raises an exception (see
      `475` for the rationale), instead of raising
      `InterruptedError`.

   Changed in version 3.15
      Accepts any real number as *timeout*, not only integer or float.

**`PIPE_BUF`**

   The minimum number of bytes which can be written without blocking to a pipe
   when the pipe has been reported as ready for writing by `select.select`,
   `poll` or another interface in this module.  This doesn't apply
   to other kinds of file-like objects such as sockets.

   This value is guaranteed by POSIX to be at least 512.

   New in version 3.2

---
Source: Python documentation, https://docs.python.org/3/library/select.html. Licence: PSF License 2, examples 0BSD.
