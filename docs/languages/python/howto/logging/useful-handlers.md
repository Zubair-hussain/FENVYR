# Logging guide: Useful Handlers

In addition to the base `Handler` class, many useful subclasses are
provided:

#. `StreamHandler` instances send messages to streams (file-like
   objects).

#. `FileHandler` instances send messages to disk files.

#. `handlers.BaseRotatingHandler` is the base class for handlers that
   rotate log files at a certain point. It is not meant to be  instantiated
   directly. Instead, use `handlers.RotatingFileHandler` or
   `handlers.TimedRotatingFileHandler`.

#. `handlers.RotatingFileHandler` instances send messages to disk
   files, with support for maximum log file sizes and log file rotation.

#. `handlers.TimedRotatingFileHandler` instances send messages to
   disk files, rotating the log file at certain timed intervals.

#. `handlers.SocketHandler` instances send messages to TCP/IP
   sockets. Since 3.4, Unix domain sockets are also supported.

#. `handlers.DatagramHandler` instances send messages to UDP
   sockets. Since 3.4, Unix domain sockets are also supported.

#. `handlers.SMTPHandler` instances send messages to a designated
   email address.

#. `handlers.SysLogHandler` instances send messages to a Unix
   syslog daemon, possibly on a remote machine.

#. `handlers.NTEventLogHandler` instances send messages to a
   Windows NT/2000/XP event log.

#. `handlers.MemoryHandler` instances send messages to a buffer
   in memory, which is flushed whenever specific criteria are met.

#. `handlers.HTTPHandler` instances send messages to an HTTP
   server using either `GET` or `POST` semantics.

#. `handlers.WatchedFileHandler` instances watch the file they are
   logging to. If the file changes, it is closed and reopened using the file
   name. This handler is only useful on Unix-like systems; Windows does not
   support the underlying mechanism used.

#. `handlers.QueueHandler` instances send messages to a queue, such as
   those implemented in the `queue` or `multiprocessing` modules.

#. `NullHandler` instances do nothing with error messages. They are used
   by library developers who want to use logging, but want to avoid the 'No
   handlers could be found for logger *XXX*' message which can be displayed if
   the library user has not configured logging. See `library-config` for
   more information.

New in version 3.1
   The `NullHandler` class.

New in version 3.2
   The `handlers.QueueHandler` class.

The `NullHandler`, `StreamHandler` and `FileHandler`
classes are defined in the core logging package. The other handlers are
defined in a sub-module, `logging.handlers`. (There is also another
sub-module, `logging.config`, for configuration functionality.)

Logged messages are formatted for presentation through instances of the
`Formatter` class. They are initialized with a format string suitable for
use with the % operator and a dictionary.

For formatting multiple messages in a batch, instances of
`BufferingFormatter` can be used. A line formatter formats each record
in the batch. To add a header or footer, override
`BufferingFormatter.formatHeader` or `BufferingFormatter.formatFooter`.

When filtering based on logger level and/or handler level is not enough,
instances of `Filter` can be added to both `Logger` and
`Handler` instances (through their `Handler.addFilter` method).
Before deciding to process a message further, both loggers and handlers consult
all their filters for permission. If any filter returns a false value, the
message is not processed further.

The basic `Filter` functionality allows filtering by specific logger
name. If this feature is used, messages sent to the named logger and its
children are allowed through the filter, and all others dropped.

---
Source: Python documentation, https://docs.python.org/3/howto/logging.html. Licence: PSF License 2, examples 0BSD.
