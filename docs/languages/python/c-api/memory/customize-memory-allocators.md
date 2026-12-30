# Memory Management: Customize Memory Allocators

New in version 3.4

**`PyMemAllocatorEx`**

   Structure used to describe a memory block allocator. The structure has
   the following fields:

   +----------------------------------------------------------+---------------------------------------+
   | Field                                                    | Meaning                               |
   +==========================================================+=======================================+
   | `void *ctx`                                            | user context passed as first argument |
   +----------------------------------------------------------+---------------------------------------+
   | `void* malloc(void *ctx, size_t size)`                 | allocate a memory block               |
   +----------------------------------------------------------+---------------------------------------+
   | `void* calloc(void *ctx, size_t nelem, size_t elsize)` | allocate a memory block initialized   |
   |                                                          | with zeros                            |
   +----------------------------------------------------------+---------------------------------------+
   | `void* realloc(void *ctx, void *ptr, size_t new_size)` | allocate or resize a memory block     |
   +----------------------------------------------------------+---------------------------------------+
   | `void free(void *ctx, void *ptr)`                      | free a memory block                   |
   +----------------------------------------------------------+---------------------------------------+

   Changed in version 3.5
      The `PyMemAllocator` structure was renamed to
      `PyMemAllocatorEx` and a new `calloc` field was added.

**`PyMemAllocatorDomain`**

   Enum used to identify an allocator domain. Domains:

   **`PYMEM_DOMAIN_RAW`**

      Functions:

      * `PyMem_RawMalloc`
      * `PyMem_RawRealloc`
      * `PyMem_RawCalloc`
      * `PyMem_RawFree`

   **`PYMEM_DOMAIN_MEM`**

      Functions:

      * `PyMem_Malloc`,
      * `PyMem_Realloc`
      * `PyMem_Calloc`
      * `PyMem_Free`

   **`PYMEM_DOMAIN_OBJ`**

      Functions:

      * `PyObject_Malloc`
      * `PyObject_Realloc`
      * `PyObject_Calloc`
      * `PyObject_Free`

**`void PyMem_GetAllocator(PyMemAllocatorDomain domain, PyMemAllocatorEx *allocator)`**

   Get the memory block allocator of the specified domain.

**`void PyMem_SetAllocator(PyMemAllocatorDomain domain, PyMemAllocatorEx *allocator)`**

   Set the memory block allocator of the specified domain.

   The new allocator must return a distinct non-`NULL` pointer when requesting
   zero bytes.

   For the `PYMEM_DOMAIN_RAW` domain, the allocator must be
   thread-safe: a `thread state` is not `attached`
   when the allocator is called.

   For the remaining domains, the allocator must also be thread-safe:
   the allocator may be called in different interpreters that do not
   share a `GIL`.

   If the new allocator is not a hook (does not call the previous allocator),
   the `PyMem_SetupDebugHooks` function must be called to reinstall the
   debug hooks on top on the new allocator.

   See also `PyPreConfig.allocator` and `Preinitialize Python
   with PyPreConfig`.

   **Warning:**

       `PyMem_SetAllocator` does have the following contract:

       * It can be called after `Py_PreInitialize` and before
         `Py_InitializeFromConfig` to install a custom memory
         allocator. There are no restrictions over the installed allocator
         other than the ones imposed by the domain (for instance, the Raw
         Domain allows the allocator to be called without an `attached thread state`).
         See `the section on allocator domains` for more
         information.

       * If called after Python has finish initializing (after
         `Py_InitializeFromConfig` has been called) the allocator
         **must** wrap the existing allocator. Substituting the current
         allocator for some other arbitrary one is **not supported**.

   Changed in version 3.12
      All allocators must be thread-safe.

**`void PyMem_SetupDebugHooks(void)`**

   Setup `debug hooks in the Python memory allocators`
   to detect memory errors.

---
Source: Python documentation, https://docs.python.org/3/c-api/memory.html. Licence: PSF License 2, examples 0BSD.
