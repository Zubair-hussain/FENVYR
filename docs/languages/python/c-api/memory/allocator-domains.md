# Memory Management: Allocator Domains

All allocating functions belong to one of three different "domains" (see also
`PyMemAllocatorDomain`). These domains represent different allocation
strategies and are optimized for different purposes. The specific details on
how every domain allocates memory or what internal functions each domain calls
is considered an implementation detail, but for debugging purposes a simplified
table can be found at `default-memory-allocators`.
The APIs used to allocate and free a block of memory must be from the same domain.
For example, `PyMem_Free` must be used to free memory allocated using `PyMem_Malloc`.

The three allocation domains are:

* Raw domain: intended for allocating memory for general-purpose memory
  buffers where the allocation *must* go to the system allocator or where the
  allocator can operate without an `attached thread state`. The memory
  is requested directly from the system. See `Raw Memory Interface`.

* "Mem" domain: intended for allocating memory for Python buffers and
  general-purpose memory buffers where the allocation must be performed with
  an `attached thread state`. The memory is taken from the Python private heap.
  See `Memory Interface`.

* Object domain: intended for allocating memory for Python objects. The
  memory is taken from the Python private heap. See `Object allocators`.

**Note:**

  The `free-threaded` build requires that only Python objects are allocated using the "object" domain
  and that all Python objects are allocated using that domain. This differs from the prior Python versions,
  where this was only a best practice and not a hard requirement.

  For example, buffers (non-Python objects) should be allocated using `PyMem_Malloc`,
  `PyMem_RawMalloc`, or `malloc`, but not `PyObject_Malloc`.

  See `Memory Allocation APIs`.

---
Source: Python documentation, https://docs.python.org/3/c-api/memory.html. Licence: PSF License 2, examples 0BSD.
