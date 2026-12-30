# pickle --- Python object serialization: Custom Reduction for Types, Functions, and Other Objects

New in version 3.8

Sometimes, `Pickler.dispatch_table` may not be flexible enough.
In particular we may want to customize pickling based on another criterion
than the object's type, or we may want to customize the pickling of
functions and classes.

For those cases, it is possible to subclass from the `Pickler` class and
implement a `Pickler.reducer_override` method. This method can return an
arbitrary reduction tuple (see `object.__reduce__`). It can alternatively return
`NotImplemented` to fallback to the traditional behavior.

If both the `Pickler.dispatch_table` and
`Pickler.reducer_override` are defined, then
`Pickler.reducer_override` method takes priority.

   For performance reasons, `Pickler.reducer_override` may not be
   called for the following objects: `None`, `True`, `False`, and
   exact instances of `int`, `float`, `bytes`,
   `str`, `dict`, `set`, `frozenset`, `list`
   and `tuple`.
   It is never called for `copyreg.Proxy` objects.

Here is a simple example where we allow pickling and reconstructing
a given class:

```python
import io
import pickle

class MyClass:
    my_attribute = 1

class MyPickler(pickle.Pickler):
    def reducer_override(self, obj):
        """Custom reducer for MyClass."""
        if getattr(obj, "__name__", None) == "MyClass":
            return type, (obj.__name__, obj.__bases__,
                          {'my_attribute': obj.my_attribute})
        else:
            # For any other object, fallback to usual reduction
            return NotImplemented

f = io.BytesIO()
p = MyPickler(f)
p.dump(MyClass)

del MyClass

unpickled_class = pickle.loads(f.getvalue())

assert isinstance(unpickled_class, type)
assert unpickled_class.__name__ == "MyClass"
assert unpickled_class.my_attribute == 1
```

---
Source: Python documentation, https://docs.python.org/3/library/pickle.html. Licence: PSF License 2, examples 0BSD.
