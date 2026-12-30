# Your first C API extension module: Module export hook

The exception you got when you tried to import the module told you that Python
is looking for a "module export function", also known as a
`module export hook`.
Let's define one.

First, add a prototype below the `#include` lines:

**Tip:**
   The prototype is not strictly necessary, but some modern compilers emit
   warnings without it.
   It's generally better to add the prototype than to disable the warning.

The `PyMODEXPORT_FUNC` macro declares the function's
return type, and adds any special linkage declarations needed
to make the function visible and usable when CPython loads it.

After the prototype, add the function itself.
For now, make it return `NULL`:

```c
PyMODEXPORT_FUNC
PyModExport_spam(void)
{
   return NULL;
}
```

Compile and load the module again.
You should get a different error this time.

```python
>>> import spam
Traceback (most recent call last):
   ...
SystemError: module export hook for module 'spam' failed without setting an exception
```

Simply returning `NULL` is *not* correct behavior for an export hook,
and CPython complains about it.
That's good -- it means that CPython found the function!
Let's now make it do something useful.

---
Source: Python documentation, https://docs.python.org/3/extending/first-extension-module.html. Licence: PSF License 2, examples 0BSD.
