# Isolating extension modules

Traditionally, state belonging to Python extension modules was kept in C
    `static` variables, which have process-wide scope. This document
    describes problems of such per-process state and shows a safer way:
    per-module state.

    The document also describes how to switch to per-module state where
    possible. This transition involves allocating space for that state, potentially
    switching from static types to heap types, and—perhaps most
    importantly—accessing per-module state from code.

---
Source: Python documentation, https://docs.python.org/3/howto/isolating-extensions.html. Licence: PSF License 2, examples 0BSD.
