# Type Objects: Creating Heap-Allocated Types

The following function is used to create `heap types`:

**`PyObject *PyType_FromSlots(const PySlot *slots)`**

   Create and return a `heap type` from a `PySlot`
   array.
   See `capi-slots` for general information on slots,
   and `pyslot_type_slot_ids` for slots specific to type creation.

   This function calls `PyType_Ready` on the new type.

   Note that this function does *not* fully match the behavior of
   calling `type()` or using the `class` statement.
   With user-provided base types or metaclasses, prefer
   `calling` `type` (or the metaclass)
   over `PyType_From*` functions.
   Specifically:

   * `object.__new__` is not called on the new class
     (and it must be set to `type.__new__`).
   * `object.__init__` is not called on the new class.
   * `object.__init_subclass__` is not called on any bases.
   * `object.__set_name__` is not called on new descriptors.

   Slots are typically defined as a global static constant arrays.
   However, sometimes slot values are not statically known at compile time.
   For example, slots like `Py_tp_bases`, `Py_tp_metaclass`
   and `Py_tp_module` require live Python objects.
   In this case, it is recommended to put such slots on the stack,
   and use `Py_slot_subslots` to refer to an array of static slots.
   For example:

```python
static const PySlot my_slots[] = {
   PySlot_STATIC_DATA(Py_tp_name, "MyClass"),
   PySlot_FUNC(Py_tp_repr, my_repr_func),
   ...
   PySlot_END
};

PyObject *make_my_class(PyObject *module) {
   PySlot all_slots[] = {
      PySlot_STATIC_DATA(Py_slot_subslots, my_slots),
      PySlot_DATA(Py_tp_module, module),
      PySlot_END
   };
   return PyType_FromSlots(all_slots);
}
```

Heap types created without the `Py_TPFLAGS_IMMUTABLETYPE` flag may be
modified, for example by setting attributes on them, as with classes defined
in Python code.
Sometimes, such modifications are necessary to fully initialize a type,
but you may wish to prevent users from changing the type after
the initialization is done:

**`int PyType_Freeze(PyTypeObject *type)`**

   Make a type immutable: set the `Py_TPFLAGS_IMMUTABLETYPE` flag.

   All base classes of *type* must be immutable.

   On success, return `0`.
   On error, set an exception and return `-1`.

   The type must not be used before it's made immutable. For example, type
   instances must not be created before the type is made immutable.

   New in version 3.14

### Type slot IDs

Most type slot IDs are named like the field names of the structures
`PyTypeObject`, `PyNumberMethods`,
`PySequenceMethods`, `PyMappingMethods` and
`PyAsyncMethods` with an added `Py_` prefix.
For example, use:

* `Py_tp_dealloc` to set `PyTypeObject.tp_dealloc`
* `Py_nb_add` to set `PyNumberMethods.nb_add`
* `Py_sq_length` to set `PySequenceMethods.sq_length`

The following slots need additional considerations when specified as slots:

* `Py_tp_name`
* `Py_tp_basicsize` and `Py_tp_extra_basicsize`
* `Py_tp_itemsize`
* `Py_tp_flags`

Additional slots do not directly correspond to a `PyTypeObject`
struct field:

* `Py_tp_token`
* `Py_tp_metaclass`
* `Py_tp_module`

The following “offset” fields cannot be set using `PyType_Slot`:

* `PyTypeObject.tp_weaklistoffset`
  (use `Py_TPFLAGS_MANAGED_WEAKREF` instead if possible)
* `PyTypeObject.tp_dictoffset`
  (use `Py_TPFLAGS_MANAGED_DICT` instead if possible)
* `PyTypeObject.tp_vectorcall_offset`
  (use `"__vectorcalloffset__"` in `PyMemberDef`)

If it is not possible to switch to a `MANAGED` flag (for example,
for vectorcall or to support Python older than 3.12), specify the
offset in `Py_tp_members`.
See `PyMemberDef documentation`
for details.

The following internal fields cannot be set at all when creating a heap
type:

* `PyTypeObject.tp_dict`,
  `PyTypeObject.tp_mro`,
  `PyTypeObject.tp_cache`,
  `PyTypeObject.tp_subclasses`, and
  `PyTypeObject.tp_weaklist`.

The `Py_tp_base` slot is equivalent to `Py_tp_bases`;
both may be set either to a type or a tuple of types.
If both are specified, the value of `Py_tp_bases`
is used.

Slot values may not be `NULL`, except for the following:

* `Py_tp_doc`
* `Py_tp_token` (for clarity, prefer `Py_TP_USE_SPEC`
  rather than `NULL`)

Changed in version 3.9
   Slots in `PyBufferProcs` may be set in the unlimited API.

Changed in version 3.11
   `PyBufferProcs.bf_getbuffer` and
   `PyBufferProcs.bf_releasebuffer` are now available
   under the `limited API`.

Changed in version 3.14
   The field `PyTypeObject.tp_vectorcall` can now be set
   using `Py_tp_vectorcall`.  See the field's documentation
   for details.

Changed in version 3.15
   The `Py_tp_bases` slot may be set to a single type object,
   making it equivalent to the `Py_tp_base` slot.
   Previously, a tuple of types was required.

The following slots correspond to fields in the underlying type structure,
but need extra remarks for use as slots:

**`Py_tp_name`**

   `Slot ID` for the name of the type,
   used to set `PyTypeObject.tp_name`.

   This slot (or `PyType_Spec.name`) is required to create a type.

   This may not be used in `PyType_Spec.slots`.
   Use `PyType_Spec.name` instead.

   **CPython detail:**

      CPython processes slots in order.
      It is recommended to put `Py_tp_name` at the beginning of the slots
      array, so that if processing of a later slots fails, error messages
      can include the name.

   New in version 3.15

**`Py_tp_basicsize`**

   `Slot ID` for the size of the instance in bytes.
   It is used to set `PyTypeObject.tp_basicsize`.

   The value must be positive.

   This may not be used in `PyType_Spec.slots`.
   Use `PyType_Spec.basicsize` instead.

   This slot may not be used with `PyType_GetSlot`.
   Use `PyTypeObject.tp_basicsize` instead if needed, but be aware
   that a type's size is often considered an implementation detail.

   New in version 3.15

**`Py_tp_extra_basicsize`**

   `Slot ID` for type data size in bytes, that is,
   how much space instances of the class need *in addition*
   to space needed for superclasses.

   The value is used, together with the size of superclasses, to set
   `PyTypeObject.tp_basicsize`.
   Python will insert padding as needed to meet
   `tp_basicsize`'s alignment requirements.

   Use `PyObject_GetTypeData` to get a pointer to subclass-specific
   memory reserved this way.

   The value must be positive.
   To specify that instances need no additional size (that is, size should be
   inherited), omit the `Py_tp_extra_basicsize` slot rather than
   set it to zero.

   Specifying both `Py_tp_basicsize` and
   `Py_tp_extra_basicsize` is an error.

   This may not be used in `PyType_Spec.slots`.
   Use negative `PyType_Spec.basicsize` instead.

   This slot may not be used with `PyType_GetSlot`.

   New in version 3.15

**`Py_tp_itemsize`**

   `Slot ID` for the size of one element of a
   variable-size type, in bytes.
   Used to set `PyTypeObject.tp_itemsize`.
   See `tp_itemsize` documentation for caveats.

   The value must be positive.

   If this slot is missing, `PyTypeObject.tp_itemsize` is inherited.
   Extending arbitrary variable-sized classes is dangerous,
   since some types use a fixed offset for variable-sized memory,
   which can then overlap fixed-sized memory used by a subclass.
   To help prevent mistakes, inheriting `itemsize` is only possible
   in the following situations:

   - The base is not variable-sized (its
     `PyTypeObject.tp_itemsize` is zero).
   - The requested `PyType_Spec.basicsize` is positive,
     suggesting that the memory layout of the base class is known.
   - The requested `PyType_Spec.basicsize` is zero,
     suggesting that the subclass does not access the instance's memory
     directly.
   - With the `Py_TPFLAGS_ITEMS_AT_END` flag.

   This may not be used in `PyType_Spec.slots`.
   Use `PyType_Spec.itemsize` instead.

   This slot may not be used with `PyType_GetSlot`.

   New in version 3.15

**`Py_tp_flags`**

   `Slot ID` for type flags, used to set
   `PyTypeObject.tp_flags`.

   The `Py_TPFLAGS_HEAPTYPE` flag is not set,
   `PyType_FromSpecWithBases` sets it automatically.

   This may not be used in `PyType_Spec.slots`.
   Use negative `PyType_Spec.basicsize` instead.

   This slot may not be used with `PyType_GetSlot`.
   Use `PyType_GetFlags` instead.

   New in version 3.15

**`Py_tp_bases`**

   `Slot ID` for base types, used to set
   `PyTypeObject.tp_bases`.

   The slot can be set to a tuple of type objects which the newly created
   type should inherit from, like the "positional arguments" of
   a Python `class definition`.

   Alternately, the slot can be set to a single type object to specify
   a single base.
   The effect is the same as specifying a one-element tuple.

   Changed in version 3.15

      Previously, `Py_tp_bases` required a tuple of types.

**`Py_tp_base`**

   Equivalent to `Py_tp_bases` (with `s` at the end).
   If both are specified, `Py_tp_bases` takes priority and
   this slot is ignored.

   Changed in version 3.15

      Previously, `Py_tp_base` required a single type, not a tuple.

      When not targeting older Python versions, prefer `Py_tp_bases`.

The following slots do not correspond to public fields in the
underlying structures:

**`Py_tp_metaclass`**

   `Slot ID` for the metaclass used to construct
   the resulting type object.
   When omitted the metaclass is derived from bases
   (`Py_tp_bases` or the *bases* argument of
   `PyType_FromMetaclass`).

   Metaclasses that override `PyTypeObject.tp_new` are not
   supported, except if `tp_new` is `NULL`.

   This may not be used in `PyType_Spec.slots`.
   Use `PyType_FromMetaclass` to specify a metaclass with
   `PyType_Spec`.

   This slot may not be used with `PyType_GetSlot`.
   Use `Py_TYPE` on the type object instead.

   New in version 3.15

**`Py_tp_module`**

   `Slot ID` for recording the module in which
   the new class is defined.

   The value must be a module object.
   The module is associated with the new type and can later be
   retrieved with `PyType_GetModule`.
   The associated module is not inherited by subclasses; it must be specified
   for each class individually.

   This may not be used in `PyType_Spec.slots`.
   Use `PyType_FromMetaclass` to specify a module with
   `PyType_Spec`.

   This slot may not be used with `PyType_GetSlot`.
   Use `PyType_GetModule` instead.

   New in version 3.15

**`Py_tp_token`**

   `Slot ID` for recording a static memory layout ID
   for a class.

   If the class is defined using a `PyType_Spec`, and that spec is
   statically allocated, the token can be set to the spec using the special
   value `Py_TP_USE_SPEC`:

```c
static PyType_Slot foo_slots[] = {
   {Py_tp_token, Py_TP_USE_SPEC},
```

   It can also be set to an arbitrary pointer, but you must ensure that:

   * The pointer outlives the class, so it's not reused for something else
     while the class exists.
   * It "belongs" to the extension module where the class lives, so it will not
     clash with other extensions.

   Use `PyType_GetBaseByToken` to check if a class's superclass has
   a given token -- that is, check whether the memory layout is compatible.

   To get the token for a given class (without considering superclasses),
   use `PyType_GetSlot` with `Py_tp_token`.

   New in version 3.14

   **`Py_TP_USE_SPEC`**

      Used as a value with `Py_tp_token` to set the token to the
      class's `PyType_Spec`.
      May only be used for classes defined using `PyType_Spec`.

      Expands to `NULL`.

      New in version 3.14

**`Py_tp_slots`**

   `Slot ID` that works like
   `Py_slot_subslots`, except it specifies an array of
   `PyType_Slot` structures.

   New in version 3.15

---
Source: Python documentation, https://docs.python.org/3/c-api/type.html. Licence: PSF License 2, examples 0BSD.
