# Logging guide: Optimization

Formatting of message arguments is deferred until it cannot be avoided.
However, computing the arguments passed to the logging method can also be
expensive, and you may want to avoid doing it if the logger will just throw
away your event. To decide what to do, you can call the
`Logger.isEnabledFor` method which takes a level argument and returns
true if the event would be created by the Logger for that level of call.
You can write code like this:

```python
if logger.isEnabledFor(logging.DEBUG):
    logger.debug('Message with %s, %s', expensive_func1(),
                                        expensive_func2())
```

so that if the logger's threshold is set above `DEBUG`, the calls to
`expensive_func1` and `expensive_func2` are never made.

**Note:** In some cases, `Logger.isEnabledFor` can itself be more
   expensive than you'd like (e.g. for deeply nested loggers where an explicit
   level is only set high up in the logger hierarchy). In such cases (or if you
   want to avoid calling a method in tight loops), you can cache the result of a
   call to `Logger.isEnabledFor` in a local or instance variable, and use
   that instead of calling the method each time. Such a cached value would only
   need to be recomputed when the logging configuration changes dynamically
   while the application is running (which is not all that common).

There are other optimizations which can be made for specific applications which
need more precise control over what logging information is collected. Here's a
list of things you can do to avoid processing during logging which you don't
need:

+-----------------------------------------------------+---------------------------------------------------+
| What you don't want to collect                      | How to avoid collecting it                        |
+=====================================================+===================================================+
| Information about where calls were made from.       | Set `logging._srcfile` to `None`.             |
|                                                     | This avoids calling `sys._getframe`, which  |
|                                                     | may help to speed up your code in environments    |
|                                                     | like PyPy (which can't speed up code that uses    |
|                                                     | `sys._getframe`).                           |
+-----------------------------------------------------+---------------------------------------------------+
| Threading information.                              | Set `logging.logThreads` to `False`.          |
+-----------------------------------------------------+---------------------------------------------------+
| Current process ID (`os.getpid`)              | Set `logging.logProcesses` to `False`.        |
+-----------------------------------------------------+---------------------------------------------------+
| Current process name when using `multiprocessing` | Set `logging.logMultiprocessing` to `False`.  |
| to manage multiple processes.                       |                                                   |
+-----------------------------------------------------+---------------------------------------------------+
| Current `asyncio.Task` name when using       | Set `logging.logAsyncioTasks` to `False`.     |
| `asyncio`.                                        |                                                   |
+-----------------------------------------------------+---------------------------------------------------+

Also note that the core logging module only includes the basic handlers. If
you don't import `logging.handlers` and `logging.config`, they won't
take up any memory.

---
Source: Python documentation, https://docs.python.org/3/howto/logging.html. Licence: PSF License 2, examples 0BSD.
