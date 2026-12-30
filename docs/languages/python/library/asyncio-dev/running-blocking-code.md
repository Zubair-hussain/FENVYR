# Developing with asyncio: Running Blocking Code

Blocking code, whether `CPU-bound` or `I/O-bound`, should not
be called directly from the event loop thread.  For example,
if a function performs a CPU-intensive calculation for 1 second,
all concurrent asyncio Tasks and IO operations would be delayed
by 1 second.

An executor can be used to run a task in a different thread,
including in a different interpreter, or even in
a different process to avoid blocking the OS thread with the
event loop.  See the `loop.run_in_executor` method for more
details.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-dev.html. Licence: PSF License 2, examples 0BSD.
