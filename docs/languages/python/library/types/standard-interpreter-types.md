# types --- Dynamic type creation and names for built-in types: Standard Interpreter Types

This module provides names for many of the types that are required to
implement a Python interpreter. It deliberately avoids including some of
the types that arise only incidentally during processing such as the
`listiterator` type.

Typical use of these names is for `isinstance` or
`issubclass` checks.

If you instantiate any of these types, note that signatures may vary between Python versions.

Standard names are defined for the following types:

**`NoneType`**

   The type of `None`.

   New in version 3.10

**`FunctionType`**

           LambdaType

   The type of user-defined functions and functions created by
   `lambda`  expressions.

   The audit event only occurs for direct instantiation of function objects,
   and is not raised for normal compilation.

**`GeneratorType`**

   The type of `generator`-iterator objects, created by
   generator functions.

**`CoroutineType`**

   The type of `coroutine` objects, created by
   `async def` functions.

   New in version 3.5

**`AsyncGeneratorType`**

   The type of `asynchronous generator`-iterator objects, created by
   asynchronous generator functions.

   New in version 3.6

**`CodeType(**kwargs)`**

   The type of `code objects` such as returned by `compile`.

   Note that the audited arguments may not match the names or positions
   required by the initializer.  The audit event only occurs for direct
   instantiation of code objects, and is not raised for normal compilation.

**`CellType`**

   The type for cell objects: such objects are used as containers for
   a function's `closure variables`.

   New in version 3.8

**`MethodType`**

   The type of methods of user-defined class instances.

**`BuiltinFunctionType`**

           BuiltinMethodType

   The type of built-in functions like `len` or `sys.exit`, and
   methods of built-in classes.  (Here, the term "built-in" means "written in
   C".)

**`WrapperDescriptorType`**

   The type of methods of some built-in data types and base classes such as
   `object.__init__` or `object.__lt__`.

   New in version 3.7

**`MethodWrapperType`**

   The type of *bound* methods of some built-in data types and base classes.
   For example it is the type of `object().__str__`.

   New in version 3.7

**`NotImplementedType`**

   The type of `NotImplemented`.

   New in version 3.10

**`MethodDescriptorType`**

   The type of methods of some built-in data types such as `str.join`.

   New in version 3.7

**`ClassMethodDescriptorType`**

   The type of *unbound* class methods of some built-in data types such as
   `dict.__dict__['fromkeys']`.

   New in version 3.7

**`ModuleType(name, doc=None)`**

   The type of `modules`. The constructor takes the name of the
   module to be created and optionally its `docstring`.

   **See also:**

      `Documentation on module objects`
         Provides details on the special attributes that can be found on
         instances of `ModuleType`.

      `importlib.util.module_from_spec`
         Modules created using the `ModuleType` constructor are
         created with many of their special attributes unset or set to default
         values. `module_from_spec` provides a more robust way of
         creating `ModuleType` instances which ensures the various
         attributes are set appropriately.

**`EllipsisType`**

   The type of `Ellipsis`.

   New in version 3.10

**`GenericAlias(t_origin, t_args)`**

   The type of `parameterized generics` such as
   `list[int]`.

   `t_origin` should be a non-parameterized generic class, such as `list`,
   `tuple` or `dict`.  `t_args` should be a `tuple` (possibly of
   length 1) of types which parameterize `t_origin`:

```python
>>> from types import GenericAlias

>>> list[int] == GenericAlias(list, (int,))
True
>>> dict[str, int] == GenericAlias(dict, (str, int))
True
```

   New in version 3.9

   Changed in version 3.9.2
      This type can now be subclassed.

   **See also:**

      `Generic Alias Types`
         In-depth documentation on instances of `types.GenericAlias`

      `585` - Type Hinting Generics In Standard Collections
         Introducing the `types.GenericAlias` class

**`UnionType`**

   The type of `union type expressions`.

   New in version 3.10

   Changed in version 3.14

      This is now an alias for `typing.Union`.

**`TracebackType(tb_next, tb_frame, tb_lasti, tb_lineno)`**

   The type of traceback objects such as found in `sys.exception().__traceback__`.

   See `the language reference` for details of the
   available attributes and operations, and guidance on creating tracebacks
   dynamically.

**`FrameType`**

   The type of `frame objects` such as found in
   `tb.tb_frame` if `tb` is a traceback object.

**`FrameLocalsProxyType`**

   The type of frame locals proxy objects, as found on the
   `frame.f_locals` attribute.

   New in version 3.15

   **See also:** `667`

**`LazyImportType`**

   The type of `lazy import proxies`.
   A proxy represents a module or an imported attribute until resolution.
   You cannot create instances of this type directly.

   A direct read of an imported global name resolves its proxy.
   Access through `globals` or
   `module.__dict__` returns the proxy itself:

```python
import types
lazy import json

isinstance(globals()["json"], types.LazyImportType)  # True
json.dumps({"key": "value"})  # Resolves the import.
isinstance(globals()["json"], types.LazyImportType)  # False
```

   New in version 3.15

   **See also:** `lazy-imports`

   **`resolve()`**

      Resolve the lazy import and return the imported module or attribute.
      This method can leave the proxy in its namespace.
      To replace the proxy explicitly, assign the result to the imported name:

```python
lazy import json
json = globals()["json"].resolve()
```

      Each call to `resolve` call does a fresh import.
      The proxy itself does not store `resolve`'s result,
      relying on the import mechanism to use `sys.modules`
      to reuse modules that have already been imported.

**`GetSetDescriptorType`**

   The type of objects defined in extension modules with `PyGetSetDef`, such
   as `FrameType.f_locals` or `array.array.typecode`.
   This type is used as
   descriptor for object attributes; it has the same purpose as the
   `property` type, but for classes defined in extension modules.

**`MemberDescriptorType`**

   The type of objects defined in extension modules with `PyMemberDef`, such
   as `datetime.timedelta.days`.  This type is used as descriptor for simple C
   data members which use standard conversion functions; it has the same purpose
   as the `property` type, but for classes defined in extension modules.

   In addition, when a class is defined with a `object.__slots__` attribute, then for
   each slot, an instance of `MemberDescriptorType` will be added as an attribute
   on the class. This allows the slot to appear in the class's `type.__dict__`.

   **CPython detail:**

      In other implementations of Python, this type may be identical to
      `GetSetDescriptorType`.

**`MappingProxyType(mapping)`**

   Read-only proxy of a mapping. It provides a dynamic view on the mapping's
   entries, which means that when the mapping changes, the view reflects these
   changes.

   `MappingProxyType`\s are `generic` over two types,
   signifying (respectively) the types of the underlying mapping's keys and
   values.

   New in version 3.3

   Changed in version 3.9

      Updated to support the new union (`|`) operator from `584`, which
      simply delegates to the underlying mapping.

   **`key in proxy`**

      Return `True` if the underlying mapping has a key *key*, else
      `False`.

   **`proxy[key]`**

      Return the item of the underlying mapping with key *key*.  Raises a
      `KeyError` if *key* is not in the underlying mapping.

   **`iter(proxy)`**

      Return an iterator over the keys of the underlying mapping.  This is a
      shortcut for `iter(proxy.keys())`.

   **`len(proxy)`**

      Return the number of items in the underlying mapping.

   **`copy()`**

      Return a shallow copy of the underlying mapping.

   **`get(key[, default])`**

      Return the value for *key* if *key* is in the underlying mapping, else
      *default*.  If *default* is not given, it defaults to `None`, so that
      this method never raises a `KeyError`.

   **`items()`**

      Return a new view of the underlying mapping's items (`(key, value)`
      pairs).

   **`keys()`**

      Return a new view of the underlying mapping's keys.

   **`values()`**

      Return a new view of the underlying mapping's values.

   **`reversed(proxy)`**

      Return a reverse iterator over the keys of the underlying mapping.

      New in version 3.9

   **`hash(proxy)`**

      Return a hash of the underlying mapping.

      New in version 3.12

**`CapsuleType`**

   The type of `capsule objects`.

   New in version 3.13

---
Source: Python documentation, https://docs.python.org/3/library/types.html. Licence: PSF License 2, examples 0BSD.
