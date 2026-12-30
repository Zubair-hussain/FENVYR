# select --- Waiting for I/O completion: Edge and level trigger polling (epoll) objects

https://linux.die.net/man/4/epoll

   The *eventmask* is a bit mask using the following constants:

   +-------------------------+------------------------------------------------+
   | Constant                | Meaning                                        |
   +=========================+================================================+
   | `EPOLLIN`        | Available for read.                            |
   +-------------------------+------------------------------------------------+
   | `EPOLLOUT`       | Available for write.                           |
   +-------------------------+------------------------------------------------+
   | `EPOLLPRI`       | Urgent data for read.                          |
   +-------------------------+------------------------------------------------+
   | `EPOLLERR`       | Error condition happened on the associated fd. |
   +-------------------------+------------------------------------------------+
   | `EPOLLHUP`       | Hang up happened on the associated fd.         |
   +-------------------------+------------------------------------------------+
   | `EPOLLET`        | Set Edge Trigger behavior, the default is      |
   |                         | Level Trigger behavior.                        |
   +-------------------------+------------------------------------------------+
   | `EPOLLONESHOT`   | Set one-shot behavior. After one event is      |
   |                         | pulled out, the fd is internally disabled.     |
   +-------------------------+------------------------------------------------+
   | `EPOLLEXCLUSIVE` | Wake only one epoll object when the            |
   |                         | associated fd has an event. The default (if    |
   |                         | this flag is not set) is to wake all epoll     |
   |                         | objects polling on an fd.                      |
   +-------------------------+------------------------------------------------+
   | `EPOLLRDHUP`     | Stream socket peer closed connection or shut   |
   |                         | down writing half of connection.               |
   +-------------------------+------------------------------------------------+
   | `EPOLLRDNORM`    | Equivalent to `EPOLLIN`                 |
   +-------------------------+------------------------------------------------+
   | `EPOLLRDBAND`    | Priority data band can be read.                |
   +-------------------------+------------------------------------------------+
   | `EPOLLWRNORM`    | Equivalent to `EPOLLOUT`.               |
   +-------------------------+------------------------------------------------+
   | `EPOLLWRBAND`    | Priority data may be written.                  |
   +-------------------------+------------------------------------------------+
   | `EPOLLMSG`       | Ignored.                                       |
   +-------------------------+------------------------------------------------+
   | `EPOLLWAKEUP`    | Prevents sleep during event waiting.           |
   +-------------------------+------------------------------------------------+

   New in version 3.6
      `EPOLLEXCLUSIVE` was added.  It's only supported by Linux Kernel 4.5
      or later.

   New in version 3.14
      `EPOLLWAKEUP` was added. It's only supported by Linux Kernel 3.5
      or later.

**`epoll.close()`**

   Close the control file descriptor of the epoll object.

**`epoll.closed`**

   `True` if the epoll object is closed.

**`epoll.fileno()`**

   Return the file descriptor number of the control fd.

**`epoll.fromfd(fd)`**

   Create an epoll object from a given file descriptor.

**`epoll.register(fd[, eventmask])`**

   Register a file descriptor *fd* with the epoll object.

**`epoll.modify(fd, eventmask)`**

   Modify a registered file descriptor *fd*.

**`epoll.unregister(fd)`**

   Remove a registered file descriptor from the epoll object.

   Changed in version 3.9
      The method no longer ignores the `errno.EBADF` error.

**`epoll.poll(timeout=None, maxevents=-1)`**

   Wait for events.
   If *timeout* is given, it specifies the length of time in seconds
   (may be non-integer) which the system will wait for events before returning.

   Changed in version 3.5
      The function is now retried with a recomputed timeout when interrupted by
      a signal, except if the signal handler raises an exception (see
      `475` for the rationale), instead of raising
      `InterruptedError`.

   Changed in version 3.15
      Accepts any real number as *timeout*, not only integer or float.

---
Source: Python documentation, https://docs.python.org/3/library/select.html. Licence: PSF License 2, examples 0BSD.
