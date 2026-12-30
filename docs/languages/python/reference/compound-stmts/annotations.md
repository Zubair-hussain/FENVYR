# Compound statements: Annotations

Changed in version 3.14
   Annotations are now lazily evaluated by default.

Variables and function parameters may carry `annotations`,
created by adding a colon after the name, followed by an expression:

```python
x: annotation = 1
def f(param: annotation): ...
```

Functions may also carry a return annotation following an arrow:

```python
def f() -> annotation: ...
```

Annotations are conventionally used for `type hints`, but this
is not enforced by the language, and in general annotations may contain arbitrary
expressions. The presence of annotations does not change the runtime semantics of
the code, except if some mechanism is used that introspects and uses the annotations
(such as `dataclasses` or `functools.singledispatch`).

By default, annotations are lazily evaluated in an `annotation scope`.
This means that they are not evaluated when the code containing the annotation is evaluated.
Instead, the interpreter saves information that can be used to evaluate the annotation later
if requested. The `annotationlib` module provides tools for evaluating annotations.

If the `future statement` `from __future__ import annotations` is present,
all annotations are instead stored as strings:

```python
>>> from __future__ import annotations
>>> def f(param: annotation): ...
>>> f.__annotations__
{'param': 'annotation'}
```

This future statement will be deprecated and removed in a future version of Python,
but not before Python 3.13 reaches its end of life (see `749`).
When it is used, introspection tools like
`annotationlib.get_annotations` and `typing.get_type_hints` are
less likely to be able to resolve annotations at runtime.

   * a class that inherits from `collections.abc.Sequence`
   * a Python class that has been registered as `collections.abc.Sequence`
   * a builtin class that has its (CPython) `Py_TPFLAGS_SEQUENCE` bit set
   * a class that inherits from any of the above

   The following standard library classes are sequences:

   * `array.array`
   * `collections.deque`
   * `list`
   * `memoryview`
   * `range`
   * `tuple`

   **Note:** Subject values of type `str`, `bytes`, and `bytearray`
      do not match sequence patterns.

   * a class that inherits from `collections.abc.Mapping`
   * a Python class that has been registered as `collections.abc.Mapping`
   * a builtin class that has its (CPython) `Py_TPFLAGS_MAPPING` bit set
   * a class that inherits from any of the above

   The standard library classes `dict` and `types.MappingProxyType`
   are mappings.

---
Source: Python documentation, https://docs.python.org/3/reference/compound_stmts.html. Licence: PSF License 2, examples 0BSD.
