# Memory Management: The mimalloc allocator

New in version 3.13

Python supports the [mimalloc](https://github.com/microsoft/mimalloc/)
allocator when the underlying platform support is available.
mimalloc is a general purpose allocator with excellent performance
characteristics, initially developed by Daan Leijen for the runtime systems
of the Koka and Lean languages.

Unlike `pymalloc`, which is optimized for small objects (512
bytes or fewer), mimalloc handles allocations of any size.

In the `free-threaded` build, mimalloc is the default
and **required** allocator for the `PYMEM_DOMAIN_MEM` and
`PYMEM_DOMAIN_OBJ` domains.  It cannot be disabled in free-threaded
builds.  The free-threaded build uses per-thread mimalloc heaps, which allows
allocation and deallocation to proceed without locking in most cases.

In the default (non-free-threaded) build, mimalloc is available but not the
default allocator.  It can be selected at runtime using
`PYTHONMALLOC`\ `=mimalloc` (or `mimalloc_debug` to include
`debug hooks`).  It can be disabled at build time
using the `--without-mimalloc` configure option, but this option
cannot be combined with `--disable-gil`.

---
Source: Python documentation, https://docs.python.org/3/c-api/memory.html. Licence: PSF License 2, examples 0BSD.
