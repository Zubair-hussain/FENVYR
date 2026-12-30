# threading --- Thread-based parallelism: GIL and performance considerations

Unlike the `multiprocessing` module, which uses separate processes to
bypass the `global interpreter lock` (GIL), the threading module operates
within a single process, meaning that all threads share the same memory space.
However, the GIL limits the performance gains of threading when it comes to
`CPU-bound` tasks, as only one thread can execute Python bytecode
at a time.
Despite this, threads remain a useful tool for achieving concurrency in many
scenarios.

As of Python 3.13, `free-threaded` builds
can disable the GIL, enabling true parallel execution of threads, but this
feature is not available by default (see `703`).

---
Source: Python documentation, https://docs.python.org/3/library/threading.html. Licence: PSF License 2, examples 0BSD.
