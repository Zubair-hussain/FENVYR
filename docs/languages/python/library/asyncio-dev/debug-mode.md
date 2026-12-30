# Developing with asyncio: Debug Mode

By default asyncio runs in production mode.  In order to ease
the development asyncio has a *debug mode*.

There are several ways to enable asyncio debug mode:

* Setting the `PYTHONASYNCIODEBUG` environment variable to `1`.

* Using the `Python Development Mode`.

* Passing `debug=True` to `asyncio.run`.

* Calling `loop.set_debug`.

In addition to enabling the debug mode, consider also:

* setting the log level of the `asyncio logger` to
  `logging.DEBUG`, for example the following snippet of code
  can be run at startup of the application:

```python
logging.basicConfig(level=logging.DEBUG)
```

* configuring the `warnings` module to display
  `ResourceWarning` warnings.  One way of doing that is by
  using the `-W` `default` command line option.

When the debug mode is enabled:

* The `loop.call_soon`, `loop.call_later` and
  `loop.call_at` methods, which are not thread-safe, raise an
  exception if they are called from a wrong thread.

* The execution time of the I/O selector is logged if it takes too long to
  perform an I/O operation.

* Callbacks taking longer than 100 milliseconds are logged.  The
  `loop.slow_callback_duration` attribute can be used to set the
  minimum execution duration in seconds that is considered "slow".

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-dev.html. Licence: PSF License 2, examples 0BSD.
