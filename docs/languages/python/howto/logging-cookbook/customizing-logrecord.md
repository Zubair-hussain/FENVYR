# Logging cookbook: Customizing LogRecord

Every logging event is represented by a `LogRecord` instance.
When an event is logged and not filtered out by a logger's level, a
`LogRecord` is created, populated with information about the event and
then passed to the handlers for that logger (and its ancestors, up to and
including the logger where further propagation up the hierarchy is disabled).
Before Python 3.2, there were only two places where this creation was done:

* `Logger.makeRecord`, which is called in the normal process of
  logging an event. This invoked `LogRecord` directly to create an
  instance.
* `makeLogRecord`, which is called with a dictionary containing
  attributes to be added to the LogRecord. This is typically invoked when a
  suitable dictionary has been received over the network (e.g. in pickle form
  via a `handlers.SocketHandler`, or as URL-encoded data via an
  `handlers.HTTPHandler`).

This has usually meant that if you need to do anything special with a
`LogRecord`, you've had to do one of the following.

* Create your own `Logger` subclass, which overrides
  `Logger.makeRecord`, and set it using `logging.setLoggerClass`
  before any loggers that you care about are instantiated.
* Add a `Filter` to a logger or handler, which does the
  necessary special manipulation you need when its
  `Filter.filter` method is called.

The first approach would be a little unwieldy in the scenario where (say)
several different libraries wanted to do different things. Each would attempt
to set its own `Logger` subclass, and the one which did this last would
win.

The second approach works reasonably well for many cases, but does not allow
you to e.g. use a specialized subclass of `LogRecord`. Library
developers can set a suitable filter on their loggers, but they would have to
remember to do this every time they introduced a new logger (which they would
do simply by adding new packages or modules and doing

```python
logger = logging.getLogger(__name__)
```

at module level). It's probably one too many things to think about.

In Python 3.2 and later, `logging.LogRecord` creation is done through a
factory, which you can specify. The factory is just a callable you can set with
`logging.setLogRecordFactory`, and interrogate with
`logging.getLogRecordFactory`. The factory is invoked with the same
signature as the `logging.LogRecord` constructor, as `LogRecord`
is the default setting for the factory.

This approach allows a custom factory to control all aspects of LogRecord
creation. For example, you could return a subclass, or just add some additional
attributes to the record once created, using a pattern similar to this:

```python
old_factory = logging.getLogRecordFactory()

def record_factory(*args, **kwargs):
    record = old_factory(*args, **kwargs)
    record.custom_attribute = 0xdecafbad
    return record

logging.setLogRecordFactory(record_factory)
```

This pattern allows different libraries to chain factories together, and as
long as they don't overwrite each other's attributes or unintentionally
overwrite the attributes provided as standard, there should be no surprises.
However, it should be borne in mind that each link in the chain adds run-time
overhead to all logging operations, and the technique should only be used when
the use of a `Filter` does not provide the desired result.

---
Source: Python documentation, https://docs.python.org/3/howto/logging-cookbook.html. Licence: PSF License 2, examples 0BSD.
