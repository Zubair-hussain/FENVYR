# How asyncio works

The `asyncio` module facilitates writing high-performance concurrent
code. By leveraging the `async`/`await` syntax, it
provides a high-level API for creating and managing event loops,
coroutines and tasks, and for performing asynchronous I/O operations. It
is used as a foundation for Python asynchronous frameworks that provide
high-performance network and web servers, database connection libraries,
distributed task queues, etc.

In this guide, we will explore how asyncio works internally: how the
event loop schedules tasks, how coroutines, futures and tasks relate to
each other, and what happens when a coroutine awaits on something. It is
not an introduction to writing asyncio programs, for that see
`coroutine` and the rest of the `asyncio` documentation.

**See also:**

   [Scaling asyncio on Free-Threaded Python](https://labs.quansight.org/blog/scaling-asyncio-on-free-threaded-python),
   a blog post by Kumar Aditya which explains the state asyncio keeps
   for each thread running an event loop and the changes that allow
   asyncio to scale across multiple threads.

   [500 Lines or Less: A Web Crawler With asyncio Coroutines](https://aosabook.org/en/500L/a-web-crawler-with-asyncio-coroutines.html)
   by A. Jesse Jiryu Davis and Guido van Rossum, which builds an event
   loop and coroutines from scratch.

---
Source: Python documentation, https://docs.python.org/3/howto/asyncio.html. Licence: PSF License 2, examples 0BSD.
