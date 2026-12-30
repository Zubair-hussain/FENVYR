# Using the C API: Assorted topics: Embedding an extension

If you want to make your module a permanent
part of the Python interpreter, you will have to change the configuration setup
and rebuild the interpreter.  On Unix, place
your file (`spammodule.c` for example) in the `Modules/` directory
of an unpacked source distribution, add a line to the file
`Modules/Setup.local` describing your file:

```sh
spam spammodule.o
```

and rebuild the interpreter by running `make` in the toplevel
directory.  You can also run `make` in the `Modules/`
subdirectory, but then you must first rebuild `Makefile` there by running
'`make` Makefile'.  (This is necessary each time you change the
`Setup` file.)

If your module requires additional libraries to link with, these can be listed
on the line in the configuration file as well, for instance:

```sh
spam spammodule.o -lX11
```

---
Source: Python documentation, https://docs.python.org/3/extending/extending.html. Licence: PSF License 2, examples 0BSD.
