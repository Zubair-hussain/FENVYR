# Memory Management: Object allocators

The following function sets, modeled after the ANSI C standard, but specifying
behavior when requesting zero bytes, are available for allocating and releasing
memory from the Python heap.

**Note:**
    There is no guarantee that the memory returned by these allocators can be
    successfully cast to a Python object when intercepting the allocating
    functions in this domain by the methods described in
    the `Customize Memory Allocators` section.

The `default object allocator` uses the
`pymalloc memory allocator`.  In the
`free-threaded` build, the default is the
`mimalloc memory allocator` instead.

**Warning:**

   There must be an `attached thread state` when using these functions.

**`void* PyObject_Malloc(size_t n)`**

   Allocates *n* bytes and returns a pointer of type `void*` to the
   allocated memory, or `NULL` if the request fails.

   Requesting zero bytes returns a distinct non-`NULL` pointer if possible, as
   if `PyObject_Malloc(1)` had been called instead. The memory will not have
   been initialized in any way.

**`void* PyObject_Calloc(size_t nelem, size_t elsize)`**

   Allocates *nelem* elements each of size *elsize* bytes and returns
   a pointer of type `void*` to the allocated memory, or `NULL` if the
   request fails. The memory is initialized to zeros.

   Requesting zero elements or elements of size zero bytes returns a distinct
   non-`NULL` pointer if possible, as if `PyObject_Calloc(1, 1)` had been called
   instead.

   New in version 3.5

**`void* PyObject_Realloc(void *p, size_t n)`**

   Resizes the memory block pointed to by *p* to *n* bytes. The contents will be
   unchanged to the minimum of the old and the new sizes.

   If *p* is `NULL`, the call is equivalent to `PyObject_Malloc(n)`; else if *n*
   is equal to zero, the memory block is resized but is not freed, and the
   returned pointer is non-`NULL`.

   Unless *p* is `NULL`, it must have been returned by a previous call to
   `PyObject_Malloc`, `PyObject_Realloc` or `PyObject_Calloc`.

   If the request fails, `PyObject_Realloc` returns `NULL` and *p* remains
   a valid pointer to the previous memory area.

**`void PyObject_Free(void *p)`**

   Frees the memory block pointed to by *p*, which must have been returned by a
   previous call to `PyObject_Malloc`, `PyObject_Realloc` or
   `PyObject_Calloc`.  Otherwise, or if `PyObject_Free(p)` has been called
   before, undefined behavior occurs.

   If *p* is `NULL`, no operation is performed.

   Do not call this directly to free an object's memory; call the type's
   `PyTypeObject.tp_free` slot instead.

   Do not use this for memory allocated by `PyObject_GC_New` or
   `PyObject_GC_NewVar`; use `PyObject_GC_Del` instead.

   **See also:**

      * `PyObject_GC_Del` is the equivalent of this function for memory
        allocated by types that support garbage collection.
      * `PyObject_Malloc`
      * `PyObject_Realloc`
      * `PyObject_Calloc`
      * `PyObject_New`
      * `PyObject_NewVar`
      * `PyType_GenericAlloc`
      * `PyTypeObject.tp_free`

---
Source: Python documentation, https://docs.python.org/3/c-api/memory.html. Licence: PSF License 2, examples 0BSD.
