# mmap --- Memory-mapped file support: ACCESS_* constants

**`ACCESS_DEFAULT`**

          ACCESS_READ
          ACCESS_WRITE
          ACCESS_COPY

   These constants specify the access mode for a memory mapping.
   `ACCESS_READ` provides read-only access, `ACCESS_WRITE`
   provides write-through access, and `ACCESS_COPY` provides
   copy-on-write access. `ACCESS_DEFAULT` defers to the *prot*
   argument of `mmap.mmap`.

---
Source: Python documentation, https://docs.python.org/3/library/mmap.html. Licence: PSF License 2, examples 0BSD.
