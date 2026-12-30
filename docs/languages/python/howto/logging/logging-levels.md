# Logging guide: Logging Levels

The numeric values of logging levels are given in the following table. These are
primarily of interest if you want to define your own levels, and need them to
have specific values relative to the predefined levels. If you define a level
with the same numeric value, it overwrites the predefined value; the predefined
name is lost.

+--------------+---------------+
| Level        | Numeric value |
+==============+===============+
| `CRITICAL` | 50            |
+--------------+---------------+
| `ERROR`    | 40            |
+--------------+---------------+
| `WARNING`  | 30            |
+--------------+---------------+
| `INFO`     | 20            |
+--------------+---------------+
| `DEBUG`    | 10            |
+--------------+---------------+
| `NOTSET`   | 0             |
+--------------+---------------+

Levels can also be associated with loggers, being set either by the developer or
through loading a saved logging configuration. When a logging method is called
on a logger, the logger compares its own level with the level associated with
the method call. If the logger's level is higher than the method call's, no
logging message is actually generated. This is the basic mechanism controlling
the verbosity of logging output.

Logging messages are encoded as instances of the `logging.LogRecord`
class. When a logger decides to actually log an event, a
`logging.LogRecord` instance is created from the logging message.

Logging messages are subjected to a dispatch mechanism through the use of
`handlers`, which are instances of subclasses of the `Handler`
class. Handlers are responsible for ensuring that a logged message (in the form
of a `LogRecord`) ends up in a particular location (or set of locations)
which is useful for the target audience for that message (such as end users,
support desk staff, system administrators, developers). Handlers are passed
`LogRecord` instances intended for particular destinations. Each logger
can have zero, one or more handlers associated with it (via the
`Logger.addHandler` method of `Logger`). In addition to any
handlers directly associated with a logger, *all handlers associated with all
ancestors of the logger* are called to dispatch the message (unless the
*propagate* flag for a logger is set to a false value, at which point the
passing to ancestor handlers stops).

Just as for loggers, handlers can have levels associated with them. A handler's
level acts as a filter in the same way as a logger's level does. If a handler
decides to actually dispatch an event, the `Handler.emit` method is used
to send the message to its destination. Most user-defined subclasses of
`Handler` will need to override this `Handler.emit`.

### Custom Levels

Defining your own levels is possible, but should not be necessary, as the
existing levels have been chosen on the basis of practical experience.
However, if you are convinced that you need custom levels, great care should
be exercised when doing this, and it is possibly *a very bad idea to define
custom levels if you are developing a library*. That's because if multiple
library authors all define their own custom levels, there is a chance that
the logging output from such multiple libraries used together will be
difficult for the using developer to control and/or interpret, because a
given numeric value might mean different things for different libraries.

---
Source: Python documentation, https://docs.python.org/3/howto/logging.html. Licence: PSF License 2, examples 0BSD.
