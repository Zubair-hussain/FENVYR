# Using the C API: Assorted topics: Keyword Parameters for Extension Functions

If you also want your function to accept
`keyword arguments`, use the `METH_KEYWORDS`
flag in combination with `METH_VARARGS`.
(`METH_KEYWORDS` can also be used with other flags; see its
documentation for the allowed combinations.)

In this case, the C function should accept a third `PyObject *` parameter
which will be a dictionary of keywords.
Use `PyArg_ParseTupleAndKeywords` to parse the arguments to such a
function.

The `PyArg_ParseTupleAndKeywords` function is declared as follows:

```python
int PyArg_ParseTupleAndKeywords(PyObject *arg, PyObject *kwdict,
                                const char *format, char * const *kwlist, ...);
```

The *arg* and *format* parameters are identical to those of the
`PyArg_ParseTuple` function.  The *kwdict* parameter is the dictionary of
keywords received as the third parameter from the Python runtime.  The *kwlist*
parameter is a `NULL`-terminated list of strings which identify the parameters;
the names are matched with the type information from *format* from left to
right.  On success, `PyArg_ParseTupleAndKeywords` returns true, otherwise
it returns false and raises an appropriate exception.

**Note:**

   Nested tuples cannot be parsed when using keyword arguments!  Keyword parameters
   passed in which are not present in the *kwlist* will cause `TypeError` to
   be raised.

Here is an example module which uses keywords, based on an example by Geoff
Philbrick (philbrick@hks.com):

```python
#define PY_SSIZE_T_CLEAN
#include <Python.h>

static PyObject *
keywdarg_parrot(PyObject *self, PyObject *args, PyObject *keywds)
{
    int voltage;
    const char *state = "a stiff";
    const char *action = "voom";
    const char *type = "Norwegian Blue";

    static char *kwlist[] = {"voltage", "state", "action", "type", NULL};

    if (!PyArg_ParseTupleAndKeywords(args, keywds, "i|sss", kwlist,
                                     &voltage, &state, &action, &type))
        return NULL;

    printf("-- This parrot wouldn't %s if you put %i Volts through it.\n",
           action, voltage);
    printf("-- Lovely plumage, the %s -- It's %s!\n", type, state);

    Py_RETURN_NONE;
}

static PyMethodDef keywdarg_methods[] = {
    /* The cast of the function is necessary since PyCFunction values
     * only take two PyObject* parameters, and keywdarg_parrot() takes
     * three.
     */
    {"parrot", (PyCFunction)(void(*)(void))keywdarg_parrot, METH_VARARGS | METH_KEYWORDS,
     "Print a lovely skit to standard output."},
    {NULL, NULL, 0, NULL}   /* sentinel */
};
```

---
Source: Python documentation, https://docs.python.org/3/extending/extending.html. Licence: PSF License 2, examples 0BSD.
