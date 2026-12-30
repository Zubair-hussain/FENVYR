# Embedding Python in Another Application: Pure Embedding

The first program aims to execute a function in a Python script. Like in the
section about the very high level interface, the Python interpreter does not
directly interact with the application (but that will change in the next
section).

The code to run a function defined in a Python script is:

This code loads a Python script using `argv[1]`, and calls the function named
in `argv[2]`.  Its integer arguments are the other values of the `argv`
array.  If you `compile and link` this program (let's call
the finished executable `call`), and use it to execute a Python
script, such as:

```python
def multiply(a,b):
    print("Will compute", a, "times", b)
    c = 0
    for i in range(0, a):
        c = c + b
    return c
```

then the result should be:

```shell-session
$ call multiply multiply 3 2
Will compute 3 times 2
Result of call: 6
```

Although the program is quite large for its functionality, most of the code is
for data conversion between Python and C, and for error reporting.  The
interesting part with respect to embedding Python starts with

```python
Py_Initialize();
pName = PyUnicode_DecodeFSDefault(argv[1]);
/* Error checking of pName left out */
pModule = PyImport_Import(pName);
```

After initializing the interpreter, the script is loaded using
`PyImport_Import`.  This routine needs a Python string as its argument,
which is constructed using the `PyUnicode_DecodeFSDefault` data
conversion routine.

```python
pFunc = PyObject_GetAttrString(pModule, argv[2]);
/* pFunc is a new reference */

if (pFunc && PyCallable_Check(pFunc)) {
    ...
}
Py_XDECREF(pFunc);
```

Once the script is loaded, the name we're looking for is retrieved using
`PyObject_GetAttrString`.  If the name exists, and the object returned is
callable, you can safely assume that it is a function.  The program then
proceeds by constructing a tuple of arguments as normal.  The call to the Python
function is then made with:

```python
pValue = PyObject_CallObject(pFunc, pArgs);
```

Upon return of the function, `pValue` is either `NULL` or it contains a
reference to the return value of the function.  Be sure to release the reference
after examining the value.

---
Source: Python documentation, https://docs.python.org/3/extending/embedding.html. Licence: PSF License 2, examples 0BSD.
