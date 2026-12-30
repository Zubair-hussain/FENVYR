# C API extension support for free threading: Memory Allocation APIs

Python's memory management C API provides functions in three different
`allocation domains`: "raw", "mem", and "object".
For thread-safety, the free-threaded build requires that only Python objects
are allocated using the object domain, and that all Python objects are
allocated using that domain.  This differs from the prior Python versions,
where this was only a best practice and not a hard requirement.

**Note:**

   Search for uses of `PyObject_Malloc` in your
   extension and check that the allocated memory is used for Python objects.
   Use `PyMem_Malloc` to allocate buffers instead of
   `PyObject_Malloc`.

---
Source: Python documentation, https://docs.python.org/3/howto/free-threading-extensions.html. Licence: PSF License 2, examples 0BSD.
