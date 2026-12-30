# Memory Management: Memory Interface

The following function sets, modeled after the ANSI C standard, but specifying
behavior when requesting zero bytes, are available for allocating and releasing
memory from the Python heap.

In the GIL-enabled build (default build) the
`default memory allocator` uses the
`pymalloc memory allocator`, whereas in the
`free-threaded build`, the default is the
`mimalloc memory allocator` instead.

**Warning:**

   There must be an `attached thread state` when using these functions.

Changed in version 3.6

   The default allocator is now pymalloc instead of system `malloc`.

Changed in version 3.13

   In the `free-threaded` build, the default allocator
   is now `mimalloc`.

**`void* PyMem_Malloc(size_t n)`**

   Allocates *n* bytes and returns a pointer of type `void*` to the
   allocated memory, or `NULL` if the request fails.

   Requesting zero bytes returns a distinct non-`NULL` pointer if possible, as
   if `PyMem_Malloc(1)` had been called instead. The memory will not have
   been initialized in any way.

**`void* PyMem_Calloc(size_t nelem, size_t elsize)`**

   Allocates *nelem* elements each of size *elsize* bytes and returns
   a pointer of type `void*` to the allocated memory, or `NULL` if the
   request fails. The memory is initialized to zeros.

   Requesting zero elements or elements of size zero bytes returns a distinct
   non-`NULL` pointer if possible, as if `PyMem_Calloc(1, 1)` had been called
   instead.

   New in version 3.5

**`void* PyMem_Realloc(void *p, size_t n)`**

   Resizes the memory block pointed to by *p* to *n* bytes. The contents will be
   unchanged to the minimum of the old and the new sizes.

   If *p* is `NULL`, the call is equivalent to `PyMem_Malloc(n)`; else if *n*
   is equal to zero, the memory block is resized but is not freed, and the
   returned pointer is non-`NULL`.

   Unless *p* is `NULL`, it must have been returned by a previous call to
   `PyMem_Malloc`, `PyMem_Realloc` or `PyMem_Calloc`.

   If the request fails, `PyMem_Realloc` returns `NULL` and *p* remains
   a valid pointer to the previous memory area.

**`void PyMem_Free(void *p)`**

   Frees the memory block pointed to by *p*, which must have been returned by a
   previous call to `PyMem_Malloc`, `PyMem_Realloc` or
   `PyMem_Calloc`.  Otherwise, or if `PyMem_Free(p)` has been called
   before, undefined behavior occurs.

   If *p* is `NULL`, no operation is performed.

The following type-oriented macros are provided for convenience.  Note  that
*TYPE* refers to any C type.

**`PyMem_New(TYPE, n)`**

   Same as `PyMem_Malloc`, but allocates `(n * sizeof(TYPE))` bytes of
   memory.  Returns a pointer cast to `TYPE*`.  The memory will not have
   been initialized in any way.

**`PyMem_Resize(p, TYPE, n)`**

   Same as `PyMem_Realloc`, but the memory block is resized to ``(n *
   sizeof(TYPE))` bytes.  Returns a pointer cast to `TYPE*``. On return,
   *p* will be a pointer to the new memory area, or `NULL` in the event of
   failure.

   This is a C preprocessor macro; *p* is always reassigned.  Save the original
   value of *p* to avoid losing memory when handling errors.

**`void PyMem_Del(void *p)`**

   Same as `PyMem_Free`.

### Deprecated aliases

These are `soft deprecated` aliases to existing functions and macros.
They exist solely for backwards compatibility.

   * * Deprecated alias
     * Corresponding function or macro
   * * .. c:macro:: PyMem_MALLOC(size)
     * `PyMem_Malloc`
   * * .. c:macro:: PyMem_NEW(type, size)
     * `PyMem_New`
   * * .. c:macro:: PyMem_REALLOC(ptr, size)
     * `PyMem_Realloc`
   * * .. c:macro:: PyMem_RESIZE(ptr, type, size)
     * `PyMem_Resize`
   * * .. c:macro:: PyMem_FREE(ptr)
     * `PyMem_Free`
   * * .. c:macro:: PyMem_DEL(ptr)
     * `PyMem_Free`

Changed in version 3.4

   The macros are now aliases of the corresponding functions and macros.
   Previously, their behavior was the same, but their use did not necessarily
   preserve binary compatibility across Python versions.

Deprecated since version 2.0

---
Source: Python documentation, https://docs.python.org/3/c-api/memory.html. Licence: PSF License 2, examples 0BSD.
