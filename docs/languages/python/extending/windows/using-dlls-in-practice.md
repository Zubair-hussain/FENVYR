# Building C and C++ Extensions on Windows: Using DLLs in Practice

Windows Python is built in Microsoft Visual C++; using other compilers may or
may not work.  The rest of this section is MSVC++ specific.

When creating DLLs in Windows, you can use the CPython library in two ways:

1. By default, inclusion of `Platforms/Windows/pyconfig.h` directly or via
   `Python.h` triggers an implicit, configure-aware link with the
   library.  The header file chooses `pythonXY_d.lib` for Debug,
   `pythonXY.lib` for Release, and `pythonX.lib` for Release with
   the `Limited API` enabled.

   To build two DLLs, spam and ni (which uses C functions found in spam), you
   could use these commands:

```python
cl /LD /I/python/include spam.c
cl /LD /I/python/include ni.c spam.lib
```

   The first command created three files: `spam.obj`, `spam.dll`
   and `spam.lib`.  `Spam.dll` does not contain any Python
   functions (such as `PyArg_ParseTuple`), but it does know how to find
   the Python code thanks to the implicitly linked `pythonXY.lib`.

   The second command created `ni.dll` (and `.obj` and
   `.lib`), which knows how to find the necessary functions from spam,
   and also from the Python executable.

2. Manually by defining `Py_NO_LINK_LIB` macro before including
   `Python.h`. You must pass `pythonXY.lib` to the linker.

   To build two DLLs, spam and ni (which uses C functions found in spam), you
   could use these commands:

```python
cl /LD /DPy_NO_LINK_LIB /I/python/include spam.c ../libs/pythonXY.lib
cl /LD /DPy_NO_LINK_LIB /I/python/include ni.c spam.lib ../libs/pythonXY.lib
```

   The first command created three files: `spam.obj`, `spam.dll`
   and `spam.lib`.  `Spam.dll` does not contain any Python
   functions (such as `PyArg_ParseTuple`), but it does know how to find
   the Python code thanks to `pythonXY.lib`.

   The second command created `ni.dll` (and `.obj` and
   `.lib`), which knows how to find the necessary functions from spam,
   and also from the Python executable.

Not every identifier is exported to the lookup table.  If you want any other
modules (including Python) to be able to see your identifiers, you have to say
`_declspec(dllexport)`, as in `void _declspec(dllexport) initspam(void)` or
`PyObject _declspec(dllexport) *NiGetSpamData(void)`.

Developer Studio will throw in a lot of import libraries that you do not really
need, adding about 100K to your executable.  To get rid of them, use the Project
Settings dialog, Link tab, to specify *ignore default libraries*.  Add the
correct `msvcrt{xx}.lib` to the list of libraries.

---
Source: Python documentation, https://docs.python.org/3/extending/windows.html. Licence: PSF License 2, examples 0BSD.
