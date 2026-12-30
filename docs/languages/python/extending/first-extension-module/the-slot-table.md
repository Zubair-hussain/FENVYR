# Your first C API extension module: The slot table

Rather than `NULL`, the export hook should return the information needed to
create a module.
Let's start with the basics: the name and docstring.

The information should be defined in an array of
`PySlot` entries, which are essentially key-value pairs.
Define this array just before your export hook:

```c
PyABIInfo_VAR(abi_info);

static PySlot spam_slots[] = {
   PySlot_STATIC_DATA(Py_mod_abi, &abi_info),
   PySlot_STATIC_DATA(Py_mod_name, "spam"),
   PySlot_STATIC_DATA(Py_mod_doc, "A wonderful module with an example function"),
   PySlot_END
};
```

The `PySlot_STATIC_DATA` macro is used when the slot value
(here: `&abi_info`, `"spam"`, and the docstring) is a pointer to constant,
statically allocated data.

The `PyABIInfo_VAR(abi_info);` macro and the `Py_mod_abi` slot
are a bit of boilerplate that helps prevent extensions compiled for
a different version of Python from crashing the interpreter.

For both `Py_mod_name` and `Py_mod_doc`, the values are C
strings -- that is, NUL-terminated, UTF-8 encoded byte arrays.

Note `PySlot_END` sentinel entry at the end.
This marks the end of the array.
If you forget it, you'll trigger undefined behavior.

The array is defined as `static` -- that is, not visible outside this `.c` file.
This will be a common theme.
CPython only needs to access the export hook; all global variables
and all other functions should generally be `static`, so that they don't
clash with other extensions.

Return this array from your export hook instead of `NULL`:

```c
PyMODEXPORT_FUNC
PyModExport_spam(void)
{
   return spam_slots;
}
```

Now, recompile and try it out:

```python
>>> import spam
>>> print(spam)
<module 'spam' from '/home/encukou/dev/cpython/spam.so'>
```

You have an extension module!
Try `help(spam)` to see the docstring.

The next step will be adding a function.

---
Source: Python documentation, https://docs.python.org/3/extending/first-extension-module.html. Licence: PSF License 2, examples 0BSD.
