# Memory Management: Raw Memory Interface

The following function sets are wrappers to the system allocator. These
functions are thread-safe, so a `thread state` does not
need to be `attached`.

The `default raw memory allocator` uses
the following functions: `malloc`, `calloc`, `realloc`
and `free`; call `malloc(1)` (or `calloc(1, 1)`) when requesting
zero bytes.

New in version 3.4

**`void* PyMem_RawMalloc(size_t n)`**

   Allocates *n* bytes and returns a pointer of type `void*` to the
   allocated memory, or `NULL` if the request fails.

   Requesting zero bytes returns a distinct non-`NULL` pointer if possible, as
   if `PyMem_RawMalloc(1)` had been called instead. The memory will not have
   been initialized in any way.

**`void* PyMem_RawCalloc(size_t nelem, size_t elsize)`**

   Allocates *nelem* elements each of size *elsize* bytes and returns
   a pointer of type `void*` to the allocated memory, or `NULL` if the
   request fails. The memory is initialized to zeros.

   Requesting zero elements or elements of size zero bytes returns a distinct
   non-`NULL` pointer if possible, as if `PyMem_RawCalloc(1, 1)` had been
   called instead.

   New in version 3.5

**`void* PyMem_RawRealloc(void *p, size_t n)`**

   Resizes the memory block pointed to by *p* to *n* bytes. The contents will
   be unchanged to the minimum of the old and the new sizes.

   If *p* is `NULL`, the call is equivalent to `PyMem_RawMalloc(n)`; else if
   *n* is equal to zero, the memory block is resized but is not freed, and the
   returned pointer is non-`NULL`.

   Unless *p* is `NULL`, it must have been returned by a previous call to
   `PyMem_RawMalloc`, `PyMem_RawRealloc` or
   `PyMem_RawCalloc`.

   If the request fails, `PyMem_RawRealloc` returns `NULL` and *p*
   remains a valid pointer to the previous memory area.

**`void PyMem_RawFree(void *p)`**

   Frees the memory block pointed to by *p*, which must have been returned by a
   previous call to `PyMem_RawMalloc`, `PyMem_RawRealloc` or
   `PyMem_RawCalloc`.  Otherwise, or if `PyMem_RawFree(p)` has been
   called before, undefined behavior occurs.

   If *p* is `NULL`, no operation is performed.

---
Source: Python documentation, https://docs.python.org/3/c-api/memory.html. Licence: PSF License 2, examples 0BSD.
