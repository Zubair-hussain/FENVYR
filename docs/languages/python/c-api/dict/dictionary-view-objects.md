# Dictionary objects: Dictionary view objects

**`int PyDictViewSet_Check(PyObject *op)`**

   Return true if *op* is a view of a set inside a dictionary. This is currently
   equivalent to `PyDictKeys_Check(op) || PyDictItems_Check(op)`. This
   function always succeeds.

**`PyTypeObject PyDictKeys_Type`**

   Type object for a view of dictionary keys. In Python, this is the type of
   the object returned by `dict.keys`.

**`int PyDictKeys_Check(PyObject *op)`**

   Return true if *op* is an instance of a dictionary keys view. This function
   always succeeds.

**`PyTypeObject PyDictValues_Type`**

   Type object for a view of dictionary values. In Python, this is the type of
   the object returned by `dict.values`.

**`int PyDictValues_Check(PyObject *op)`**

   Return true if *op* is an instance of a dictionary values view. This function
   always succeeds.

**`PyTypeObject PyDictItems_Type`**

   Type object for a view of dictionary items. In Python, this is the type of
   the object returned by `dict.items`.

**`int PyDictItems_Check(PyObject *op)`**

   Return true if *op* is an instance of a dictionary items view. This function
   always succeeds.

---
Source: Python documentation, https://docs.python.org/3/c-api/dict.html. Licence: PSF License 2, examples 0BSD.
