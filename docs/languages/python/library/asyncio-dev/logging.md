# Developing with asyncio: Logging

asyncio uses the `logging` module and all logging is performed
via the `"asyncio"` logger.

The `"asyncio"` logger does not set a log level of its own, so the
level of the root logger is used, which is `logging.WARNING`
by default.  It can be easily adjusted:

```python
logging.getLogger("asyncio").setLevel(logging.WARNING)
```

Network logging can block the event loop. It is recommended to use
a separate thread for handling logs or use non-blocking IO. For example,
see `blocking-handlers`.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-dev.html. Licence: PSF License 2, examples 0BSD.
