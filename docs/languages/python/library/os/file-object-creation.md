# os --- Miscellaneous operating system interfaces: File Object Creation

These functions create new `file objects`.  (See also
`os.open` for opening file descriptors.)

**`fdopen(fd, *args, **kwargs)`**

   Return an open file object connected to the file descriptor *fd*.  This is an
   alias of the `open` built-in function and accepts the same arguments.
   The only difference is that the first argument of `fdopen` must always
   be an integer.

---
Source: Python documentation, https://docs.python.org/3/library/os.html. Licence: PSF License 2, examples 0BSD.
