# Dictionary objects: Ordered dictionaries

Python's C API provides interface for `collections.OrderedDict` from C.
Since Python 3.7, dictionaries are ordered by default, so there is usually
little need for these functions; prefer `PyDict*` where possible.

**`PyTypeObject PyODict_Type`**

   Type object for ordered dictionaries. This is the same object as
   `collections.OrderedDict` in the Python layer.

**`int PyODict_Check(PyObject *od)`**

   Return true if *od* is an ordered dictionary object or an instance of a
   subtype of the `collections.OrderedDict` type.  This function
   always succeeds.

**`int PyODict_CheckExact(PyObject *od)`**

   Return true if *od* is an ordered dictionary object, but not an instance of
   a subtype of the `collections.OrderedDict` type.
   This function always succeeds.

**`PyTypeObject PyODictKeys_Type`**

   Analogous to `PyDictKeys_Type` for ordered dictionaries.

**`PyTypeObject PyODictValues_Type`**

   Analogous to `PyDictValues_Type` for ordered dictionaries.

**`PyTypeObject PyODictItems_Type`**

   Analogous to `PyDictItems_Type` for ordered dictionaries.

**`PyObject *PyODict_New(void)`**

   Return a new empty ordered dictionary, or `NULL` on failure.

   This is analogous to `PyDict_New`.

**`int PyODict_SetItem(PyObject *od, PyObject *key, PyObject *value)`**

   Insert *value* into the ordered dictionary *od* with a key of *key*.
   Return `0` on success or `-1` with an exception set on failure.

   This is analogous to `PyDict_SetItem`.

**`int PyODict_DelItem(PyObject *od, PyObject *key)`**

   Remove the entry in the ordered dictionary *od* with key *key*.
   Return `0` on success or `-1` with an exception set on failure.

   This is analogous to `PyDict_DelItem`.

These are `soft deprecated` aliases to `PyDict` APIs:

   * * `PyODict`
     * `PyDict`
   * * .. c:macro:: PyODict_GetItem(od, key)
     * `PyDict_GetItem`
   * * .. c:macro:: PyODict_GetItemWithError(od, key)
     * `PyDict_GetItemWithError`
   * * .. c:macro:: PyODict_GetItemString(od, key)
     * `PyDict_GetItemString`
   * * .. c:macro:: PyODict_Contains(od, key)
     * `PyDict_Contains`
   * * .. c:macro:: PyODict_Size(od)
     * `PyDict_Size`
   * * .. c:macro:: PyODict_SIZE(od)
     * `PyDict_GET_SIZE`

---
Source: Python documentation, https://docs.python.org/3/c-api/dict.html. Licence: PSF License 2, examples 0BSD.
