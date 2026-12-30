# Your first C API extension module: Appendix: Other build tools

You should be able to follow this tutorial -- except the
*Running your build tool* section itself -- with a build tool other
than `meson-python`.

The Python Packaging User Guide has a [list of recommended tools](https://packaging.python.org/en/latest/guides/tool-recommendations/#build-backends-for-extension-modules);
be sure to choose one for the C language.

### Workaround for missing PyInit function

If your build tool output complains about missing `PyInit_spam`,
add the following function to your module for now:

```c
// A workaround
void *PyInit_spam(void) { return NULL; }
```

This is a shim for an old-style `initialization function`,
which was required in extension modules for CPython 3.14 and below.
Current CPython does not need it, but some build tools may still assume that
all extension modules need to define it.

If you use this workaround, you will get the exception
`SystemError: initialization of spam failed without raising an exception`
instead of
`ImportError: dynamic module does not define module export function`.

### Compiling directly

Using a third-party build tool is heavily recommended,
as it will take care of various details of your platform and Python
installation, of naming the resulting extension, and, later, of distributing
your work.

If you are building an extension for as *specific* system, or for yourself
only, you might instead want to run your compiler directly.
The way to do this is system-specific; be prepared for issues you will need
to solve yourself.

#### Linux

On Linux, the Python development package may include a `python3-config`
command that prints out the required compiler flags.
If you use it, check that it corresponds to the CPython interpreter you'll use
to load the module.
Then, start with the following command:

```sh
gcc --shared $(python3-config --cflags --ldflags) spammodule.c -o spam.so
```

This should generate a `spam.so` file that you need to put in a directory
on `sys.path`.

   The `AndSize` part of the name refers to the fact that this function can
   also retrieve the size of the buffer, using an output argument.
   We don't need this, so we set the second argument to NULL.

---
Source: Python documentation, https://docs.python.org/3/extending/first-extension-module.html. Licence: PSF License 2, examples 0BSD.
