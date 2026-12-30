# Memory Management: tracemalloc C API

New in version 3.7

**`int PyTraceMalloc_Track(unsigned int domain, uintptr_t ptr, size_t size)`**

   Track an allocated memory block in the `tracemalloc` module.

   Return `0` on success, return `-1` on error (failed to allocate memory to
   store the trace). Return `-2` if tracemalloc is disabled.

   If memory block is already tracked, update the existing trace.

**`int PyTraceMalloc_Untrack(unsigned int domain, uintptr_t ptr)`**

   Untrack an allocated memory block in the `tracemalloc` module.
   Do nothing if the block was not tracked.

   Return `-2` if tracemalloc is disabled, otherwise return `0`.

---
Source: Python documentation, https://docs.python.org/3/c-api/memory.html. Licence: PSF License 2, examples 0BSD.
