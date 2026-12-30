# annotationlib --- Functionality for introspecting annotations: Recipes

### Using annotations in a metaclass

A `metaclass` may want to inspect or even modify the annotations
in a class body during class creation. Doing so requires retrieving annotations
from the class namespace dictionary. For classes created with
`from __future__ import annotations`, the annotations will be in the `__annotations__`
key of the dictionary. For other classes with annotations,
`get_annotate_from_class_namespace` can be used to get the
annotate function, and `call_annotate_function` can be used to call it and
retrieve the annotations. Using the `Format.FORWARDREF` format will usually
be best, because this allows the annotations to refer to names that cannot yet be
resolved when the class is created.

To modify the annotations, it is best to create a wrapper annotate function
that calls the original annotate function, makes any necessary adjustments, and
returns the result.

Below is an example of a metaclass that filters out all `typing.ClassVar`
annotations from the class and puts them in a separate attribute:

```python
import annotationlib
import typing

class ClassVarSeparator(type):
   def __new__(mcls, name, bases, ns):
      if "__annotations__" in ns:  # from __future__ import annotations
         annotations = ns["__annotations__"]
         classvar_keys = {
            key for key, value in annotations.items()
            # Use string comparison for simplicity; a more robust solution
            # could use annotationlib.ForwardRef.evaluate
            if value.startswith("ClassVar")
         }
         classvars = {key: annotations[key] for key in classvar_keys}
         ns["__annotations__"] = {
            key: value for key, value in annotations.items()
            if key not in classvar_keys
         }
         wrapped_annotate = None
      elif annotate := annotationlib.get_annotate_from_class_namespace(ns):
         annotations = annotationlib.call_annotate_function(
            annotate, format=annotationlib.Format.FORWARDREF
         )
         classvar_keys = {
            key for key, value in annotations.items()
            if typing.get_origin(value) is typing.ClassVar
         }
         classvars = {key: annotations[key] for key in classvar_keys}

         def wrapped_annotate(format):
            annos = annotationlib.call_annotate_function(annotate, format, owner=typ)
            return {key: value for key, value in annos.items() if key not in classvar_keys}

      else:  # no annotations
         classvars = {}
         wrapped_annotate = None
      typ = super().__new__(mcls, name, bases, ns)

      if wrapped_annotate is not None:
         # Wrap the original __annotate__ with a wrapper that removes ClassVars
         typ.__annotate__ = wrapped_annotate
      typ.classvars = classvars  # Store the ClassVars in a separate attribute
      return typ
```

### Creating a custom callable annotate function

Custom `annotate functions` may be literal functions like those
automatically generated for functions, classes, and modules. Or, they may wish to utilise
the encapsulation provided by classes, in which case any `callable` can be used as
an `annotate function`.

To provide the `Format.VALUE`, `Format.STRING`, or
`Format.FORWARDREF` formats directly, an `annotate function` must provide
the following attribute:

* A callable `__call__` with signature `__call__(format, /) -> dict`, that does not
  raise a `NotImplementedError` when called with a supported format.

To provide the `Format.VALUE_WITH_FAKE_GLOBALS` format, which is used to
automatically generate `Format.STRING` or `Format.FORWARDREF` if they are
not supported directly, `annotate functions` must provide the
following attributes:

* A callable `__call__` with signature `__call__(format, /) -> dict`, that does not
  raise a `NotImplementedError` when called with
  `Format.VALUE_WITH_FAKE_GLOBALS`.
* A `code object` `__code__` containing the compiled code for the
  annotate function.
* Optional: A tuple of the function's positional defaults `__defaults__`, if the
  function represented by `__code__` uses any positional defaults.
* Optional: A dict of the function's keyword defaults `__kwdefaults__`, if the function
  represented by `__code__` uses any keyword defaults.
* Optional: All other `function attributes`.

```python
class Annotate:
    called_formats = []

    def __call__(self, format=None, /, *, _self=None):
        # When called with fake globals, `_self` will be the
        # actual self value, and `self` will be the format.
        if _self is not None:
            self, format = _self, self

        self.called_formats.append(format)
        if format <= 2:  # VALUE or VALUE_WITH_FAKE_GLOBALS
            return {"x": MyType}
        raise NotImplementedError

    __code__ = __call__.__code__
    __defaults__ = (None,)
    __kwdefaults__ = property(lambda self: dict(_self=self))

    __globals__ = {}
    __builtins__ = {}
    __closure__ = None
```

This can then be called with:

```python
>>> from annotationlib import call_annotate_function, Format
>>> call_annotate_function(Annotate(), format=Format.STRING)
{'x': 'MyType'}
```

Or used as the annotate function for an object:

```python
>>> from annotationlib import get_annotations, Format
>>> class C:
...   pass
>>> C.__annotate__ = Annotate()
>>> get_annotations(C, format=Format.STRING)
{'x': 'MyType'}
```

---
Source: Python documentation, https://docs.python.org/3/library/annotationlib.html. Licence: PSF License 2, examples 0BSD.
