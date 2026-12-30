# Common Object Structures: Accessing attributes of extension types

**`PyMemberDef`**

   Structure which describes an attribute of a type which corresponds to a C
   struct member.
   When defining a class, put a NULL-terminated array of these
   structures in the `PyTypeObject.tp_members` slot.

   Its fields are, in order:

   **`const char* name`**

         Name of the member.
         A NULL value marks the end of a `PyMemberDef[]` array.

         The string should be static, no copy is made of it.

   **`int type`**

      The type of the member in the C struct.
      See `PyMemberDef-types` for the possible values.

   **`Py_ssize_t offset`**

      The offset in bytes that the member is located on the type’s object struct.

   **`int flags`**

      Zero or more of the `PyMemberDef-flags`, combined using bitwise OR.

   **`const char* doc`**

      The docstring, or NULL.
      The string should be static, no copy is made of it.
      Typically, it is defined using `PyDoc_STR`.

   By default (when `PyMemberDef.flags` is `0`), members allow
   both read and write access.
   Use the `Py_READONLY` flag for read-only access.
   Certain types, like `Py_T_STRING`, imply `Py_READONLY`.
   Only `Py_T_OBJECT_EX` (and legacy `T_OBJECT`) members can
   be deleted.

   For heap-allocated types (created using `PyType_FromSpec` or similar),
   `PyMemberDef` may contain a definition for the special member
   `"__vectorcalloffset__"`, corresponding to
   `PyTypeObject.tp_vectorcall_offset` in type objects.
   This member must be defined with `Py_T_PYSSIZET`, and either
   `Py_READONLY` or `Py_READONLY | Py_RELATIVE_OFFSET`. For example:

```python
static PyMemberDef spam_type_members[] = {
    {"__vectorcalloffset__", Py_T_PYSSIZET,
     offsetof(Spam_object, vectorcall), Py_READONLY},
    {NULL}  /* Sentinel */
};
```

   (You may need to `#include <stddef.h>` for `offsetof`.)

   The legacy offsets `PyTypeObject.tp_dictoffset` and
   `PyTypeObject.tp_weaklistoffset` can be defined similarly using
   `"__dictoffset__"` and `"__weaklistoffset__"` members, but extensions
   are strongly encouraged to use `Py_TPFLAGS_MANAGED_DICT` and
   `Py_TPFLAGS_MANAGED_WEAKREF` instead.

   Changed in version 3.12

      `PyMemberDef` is always available.
      Previously, it required including `"structmember.h"`.

   Changed in version 3.14

      `Py_RELATIVE_OFFSET` is now allowed for
      `"__vectorcalloffset__"`, `"__dictoffset__"` and
      `"__weaklistoffset__"`.

**`PyObject* PyMember_GetOne(const char *obj_addr, struct PyMemberDef *m)`**

   Get an attribute belonging to the object at address *obj_addr*.  The
   attribute is described by `PyMemberDef` *m*.  Returns `NULL`
   on error.

   Changed in version 3.12

      `PyMember_GetOne` is always available.
      Previously, it required including `"structmember.h"`.

**`int PyMember_SetOne(char *obj_addr, struct PyMemberDef *m, PyObject *o)`**

   Set an attribute belonging to the object at address *obj_addr* to object *o*.
   The attribute to set is described by `PyMemberDef` *m*.  Returns `0`
   if successful and a negative value on failure.

   Changed in version 3.12

      `PyMember_SetOne` is always available.
      Previously, it required including `"structmember.h"`.

### Member flags

The following flags can be used with `PyMemberDef.flags`:

**`Py_READONLY`**

   Not writable.

**`Py_AUDIT_READ`**

   Emit an `object.__getattr__` `audit event`
   before reading.

**`Py_RELATIVE_OFFSET`**

   Indicates that the `PyMemberDef.offset` of this `PyMemberDef`
   entry indicates an offset from the subclass-specific data, rather than
   from `PyObject`.

   Can only be used as part of the `Py_tp_members`
   `slot` when creating a class using negative
   `PyType_Spec.basicsize`.
   It is mandatory in that case.
   When setting `PyTypeObject.tp_members` from the slot during
   class creation, Python clears the flag and sets
   `PyMemberDef.offset` to the offset from the `PyObject` struct.

Changed in version 3.10

   The `RESTRICTED`, `READ_RESTRICTED` and
   `WRITE_RESTRICTED` macros available with
   `#include "structmember.h"` are deprecated.
   `READ_RESTRICTED` and `RESTRICTED` are equivalent to
   `Py_AUDIT_READ`; `WRITE_RESTRICTED` does nothing.

Changed in version 3.12

   The `READONLY` macro was renamed to `Py_READONLY`.
   The `PY_AUDIT_READ` macro was renamed with the `Py_` prefix.
   The new names are now always available.
   Previously, these required `#include "structmember.h"`.
   The header is still available and it provides the old names.

**`PY_AUDIT_READ`**

   Soft-deprecated alias of `Py_AUDIT_READ` (note capitalization of
   the `y`).
   Only available with  `#include "structmember.h"`.

      Use `Py_AUDIT_READ` instead.

**`PY_WRITE_RESTRICTED`**

   A member flag that has no effect, retained solely for backwards compatibility.
   This is only available with `#include "structmember.h"`.

      Omit this flag instead.

### Member types

`PyMemberDef.type` can be one of the following macros corresponding
to various C types.
When the member is accessed in Python, it will be converted to the
equivalent Python type.
When it is set from Python, it will be converted back to the C type.
If that is not possible, an exception such as `TypeError` or
`ValueError` is raised.

Unless marked (D), attributes defined this way cannot be deleted
using e.g. `del` or `delattr`.

   These values are available when compiling for the
   `Stable ABI` since version 3.12.

      :align: left

      * - Macro name
        - C type
        - Python type
      * - .. c:macro:: Py_T_BYTE
        - `char`
        - `int`
      * - .. c:macro:: Py_T_SHORT
        - `short`
        - `int`
      * - .. c:macro:: Py_T_INT
        - `int`
        - `int`
      * - .. c:macro:: Py_T_LONG
        - `long`
        - `int`
      * - .. c:macro:: Py_T_LONGLONG
        - `long long`
        - `int`
      * - .. c:macro:: Py_T_UBYTE
        - `unsigned char`
        - `int`
      * - .. c:macro:: Py_T_UINT
        - `unsigned int`
        - `int`
      * - .. c:macro:: Py_T_USHORT
        - `unsigned short`
        - `int`
      * - .. c:macro:: Py_T_ULONG
        - `unsigned long`
        - `int`
      * - .. c:macro:: Py_T_ULONGLONG
        - `unsigned long long`
        - `int`
      * - .. c:macro:: Py_T_PYSSIZET
        - `Py_ssize_t`
        - `int`
      * - .. c:macro:: Py_T_FLOAT
        - `float`
        - `float`
      * - .. c:macro:: Py_T_DOUBLE
        - `double`
        - `float`
      * - .. c:macro:: Py_T_BOOL
        - `char` (written as 0 or 1)
        - `bool`
      * - .. c:macro:: Py_T_STRING
        - `const char *` (*)
        - `str` (RO)
      * - .. c:macro:: Py_T_STRING_INPLACE
        - `const char[]` (*)
        - `str` (RO)
      * - .. c:macro:: Py_T_CHAR
        - `char` (0-127)
        - `str` (**)
      * - .. c:macro:: Py_T_OBJECT_EX
        - `PyObject *`
        - `object` (D)

   (*): Zero-terminated, UTF8-encoded C string.
   With `Py_T_STRING` the C representation is a pointer;
   with `Py_T_STRING_INPLACE` the string is stored directly
   in the structure.

   (**): String of length 1. Only ASCII is accepted.

   (RO): Implies `Py_READONLY`.

   (D): Can be deleted, in which case the pointer is set to `NULL`.
   Reading a `NULL` pointer raises `AttributeError`.

New in version 3.12

   In previous versions, the macros were only available with
   `#include "structmember.h"` and were named without the `Py_` prefix
   (e.g. as `T_INT`).
   The header is still available and contains the old names, along with
   the following deprecated types:

   **`T_OBJECT`**

      Like `Py_T_OBJECT_EX`, but `NULL` is converted to `None`.
      This results in surprising behavior in Python: deleting the attribute
      effectively sets it to `None`.

   **`T_NONE`**

      Always `None`. Must be used with `Py_READONLY`.

### Defining Getters and Setters

**`PyGetSetDef`**

   Structure to define property-like access for a type. See also description of
   the `PyTypeObject.tp_getset` slot.

   **`const char* name`**

      attribute name

   **`getter get`**

      C function to get the attribute.

   **`setter set`**

      Optional C function to set or delete the attribute.
      If `NULL`, the attribute is read-only.

   **`const char* doc`**

      optional docstring

   **`void* closure`**

      Optional user data pointer, providing additional data for getter and setter.

**`PyObject *(*getter)(PyObject *, void *)`**

   The `get` function takes one `PyObject*` parameter (the
   instance) and a user data pointer (the associated `closure`):

   It should return a new reference on success or `NULL` with a set exception
   on failure.

**`int (*setter)(PyObject *, PyObject *, void *)`**

   `set` functions take two `PyObject*` parameters (the instance and
   the value to be set) and a user data pointer (the associated `closure`):

   In case the attribute should be deleted the second parameter is `NULL`.
   Should return `0` on success or `-1` with a set exception on failure.

---
Source: Python documentation, https://docs.python.org/3/c-api/structures.html. Licence: PSF License 2, examples 0BSD.
