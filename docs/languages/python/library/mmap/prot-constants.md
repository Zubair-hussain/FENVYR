# mmap --- Memory-mapped file support: PROT_* constants

**`PROT_READ`**

          PROT_WRITE
          PROT_EXEC

   Memory protection flags accepted by the *prot* argument of
   `mmap.mmap`. `PROT_READ` allows pages to be read,
   `PROT_WRITE` allows pages to be written, and `PROT_EXEC` allows
   pages to be executed. Values can be combined using the bitwise OR operator.
   Not every option is present on every system.

---
Source: Python documentation, https://docs.python.org/3/library/mmap.html. Licence: PSF License 2, examples 0BSD.
