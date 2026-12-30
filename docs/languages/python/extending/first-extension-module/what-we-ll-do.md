# Your first C API extension module: What we'll do

Let's create an extension module called `spam` [#why-spam]_,
which will include a Python interface to the C
standard library function `system`.
This function is defined in `stdlib.h`.
It takes a C string as argument, runs the argument as a system
command, and returns a result value as an integer.
A manual page for `system` might summarize it this way:

```python
#include <stdlib.h>
int system(const char *command);
```

Note that like many functions in the C standard library,
this function is already exposed in Python.
In production, use `os.system` or `subprocess.run`
rather than the module you'll write here.

We want this function to be callable from Python as follows:

```python
>>> import spam
>>> status = spam.system("whoami")
User Name
>>> status
0
```

**Note:**

   The system command `whoami` prints out your username.
   It's useful in tutorials like this one because it has the same name on
   both Unix and Windows.

---
Source: Python documentation, https://docs.python.org/3/extending/first-extension-module.html. Licence: PSF License 2, examples 0BSD.
