# concurrent.futures --- Launching parallel tasks

**`concurrent.futures`**

New in version 3.2

**Source code:** `Lib/concurrent/futures/thread.py`,
`Lib/concurrent/futures/process.py`,
and `Lib/concurrent/futures/interpreter.py`

--------------

The `concurrent.futures` module provides a high-level interface for
asynchronously executing callables.

The asynchronous execution can be performed with threads, using
`ThreadPoolExecutor` or `InterpreterPoolExecutor`,
or separate processes, using `ProcessPoolExecutor`.
Each implements the same interface, which is defined
by the abstract `Executor` class.

`concurrent.futures.Future` must not be confused with
`asyncio.Future`, which is designed for use with `asyncio`
tasks and coroutines. See the `asyncio's Future`
documentation for a detailed comparison of the two.

---
Source: Python documentation, https://docs.python.org/3/library/concurrent.futures.html. Licence: PSF License 2, examples 0BSD.
