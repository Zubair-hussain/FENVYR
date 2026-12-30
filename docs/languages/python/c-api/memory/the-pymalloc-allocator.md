# Memory Management: The pymalloc allocator

Python has a *pymalloc* allocator optimized for small objects (smaller or equal
to 512 bytes) with a short lifetime. It uses memory mappings called "arenas"
with a fixed size of either 256 KiB on 32-bit platforms or 1 MiB on 64-bit
platforms. When Python is configured with `--with-pymalloc-hugepages`,
the arena size on 64-bit platforms is increased to 2 MiB to match the huge page
size, and arena allocation will attempt to use huge pages (`MAP_HUGETLB` on
Linux, `MEM_LARGE_PAGES` on Windows) with automatic fallback to regular pages.
It falls back to `PyMem_RawMalloc` and
`PyMem_RawRealloc` for allocations larger than 512 bytes.

*pymalloc* is the `default allocator` of the
`PYMEM_DOMAIN_MEM` (ex: `PyMem_Malloc`) and
`PYMEM_DOMAIN_OBJ` (ex: `PyObject_Malloc`) domains.

The arena allocator uses the following functions:

* `VirtualAlloc` and `VirtualFree` on Windows,
* `mmap` and `munmap` if available,
* `malloc` and `free` otherwise.

This allocator is disabled if Python is configured with the
the `PYTHONMALLOC` environment variable (ex: `PYTHONMALLOC=malloc`).

The pymalloc allocator is disabled by default when Python is built with
a sanitizer which does not track pymalloc allocations
(`--with-address-sanitizer`, `--with-hwaddress-sanitizer`,
Use `PYTHONMALLOC=pymalloc` to enable pymalloc.

### Customize pymalloc Arena Allocator

New in version 3.4

**`PyObjectArenaAllocator`**

   Structure used to describe an arena allocator. The structure has
   three fields:

   +--------------------------------------------------+---------------------------------------+
   | Field                                            | Meaning                               |
   +==================================================+=======================================+
   | `void *ctx`                                    | user context passed as first argument |
   +--------------------------------------------------+---------------------------------------+
   | `void* alloc(void *ctx, size_t size)`          | allocate an arena of size bytes       |
   +--------------------------------------------------+---------------------------------------+
   | `void free(void *ctx, void *ptr, size_t size)` | free an arena                         |
   +--------------------------------------------------+---------------------------------------+

**`void PyObject_GetArenaAllocator(PyObjectArenaAllocator *allocator)`**

   Get the arena allocator.

**`void PyObject_SetArenaAllocator(PyObjectArenaAllocator *allocator)`**

   Set the arena allocator.

---
Source: Python documentation, https://docs.python.org/3/c-api/memory.html. Licence: PSF License 2, examples 0BSD.
