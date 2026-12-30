# mmap --- Memory-mapped file support: MADV_* constants

**`MADV_NORMAL`**

          MADV_RANDOM
          MADV_SEQUENTIAL
          MADV_WILLNEED
          MADV_DONTNEED
          MADV_REMOVE
          MADV_DONTFORK
          MADV_DOFORK
          MADV_HWPOISON
          MADV_MERGEABLE
          MADV_UNMERGEABLE
          MADV_SOFT_OFFLINE
          MADV_HUGEPAGE
          MADV_NOHUGEPAGE
          MADV_DONTDUMP
          MADV_DODUMP
          MADV_FREE
          MADV_NOSYNC
          MADV_AUTOSYNC
          MADV_NOCORE
          MADV_CORE
          MADV_PROTECT
          MADV_FREE_REUSABLE
          MADV_FREE_REUSE

   These options can be passed to `mmap.madvise`.  Not every option will
   be present on every system.

   Availability: Systems with the madvise() system call.

   New in version 3.8

---
Source: Python documentation, https://docs.python.org/3/library/mmap.html. Licence: PSF License 2, examples 0BSD.
