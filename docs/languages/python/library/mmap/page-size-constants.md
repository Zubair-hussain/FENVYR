# mmap --- Memory-mapped file support: Page size constants

**`PAGESIZE`**

          ALLOCATIONGRANULARITY

   `PAGESIZE` is the system memory page size in bytes.
   `ALLOCATIONGRANULARITY` is the minimum alignment in bytes required
   for the *offset* argument of `mmap.mmap`. On Unix,
   `ALLOCATIONGRANULARITY` is equal to `PAGESIZE`.

---
Source: Python documentation, https://docs.python.org/3/library/mmap.html. Licence: PSF License 2, examples 0BSD.
