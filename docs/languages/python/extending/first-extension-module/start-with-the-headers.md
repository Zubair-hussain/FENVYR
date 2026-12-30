# Your first C API extension module: Start with the headers

Begin by creating a directory for this tutorial, and switching to it
on the command line.
Then, create a file named `spammodule.c` in your directory.
[#why-spammodule]_

In this file, we'll include two headers: `Python.h` to pull in
all declarations of the Python C API, and `stdlib.h` for the
`system` function. [#stdlib-h]_

Add the following lines to `spammodule.c`:

Be sure to put `stdlib.h`, and any other standard library includes,
*after* `Python.h`.
On some systems, Python may define some pre-processor definitions
that affect the standard headers.

---
Source: Python documentation, https://docs.python.org/3/extending/first-extension-module.html. Licence: PSF License 2, examples 0BSD.
