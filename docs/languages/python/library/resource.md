# resource --- Resource usage information

**`resource`**

--------------

This module provides basic mechanisms for measuring and controlling system
resources utilized by a program.

Symbolic constants are used to specify particular system resources and to
request usage information about either the current process or its children.

An `OSError` is raised on syscall failure.

**`error`**

   A deprecated alias of `OSError`.

   Changed in version 3.3
      Following `3151`, this class was made an alias of `OSError`.

---
Source: Python documentation, https://docs.python.org/3/library/resource.html. Licence: PSF License 2, examples 0BSD.
