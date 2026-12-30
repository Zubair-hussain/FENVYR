# annotationlib --- Functionality for introspecting annotations: Limitations of the FORWARDREF format

The `Format.FORWARDREF` format aims to produce real values as much
as possible, with anything that cannot be resolved replaced with
`ForwardRef` objects. It is affected by broadly the same Limitations
as the `Format.STRING` format: annotations that perform operations on
literals or that use unsupported expression types may raise exceptions when
evaluated using the `Format.FORWARDREF` format.

Below are a few examples of the behavior with unsupported expressions:

```python
>>> from annotationlib import get_annotations, Format
>>> def zerodiv(x: 1 / 0): ...
>>> get_annotations(zerodiv, format=Format.STRING)
Traceback (most recent call last):
  ...
ZeroDivisionError: division by zero
>>> get_annotations(zerodiv, format=Format.FORWARDREF)
Traceback (most recent call last):
  ...
ZeroDivisionError: division by zero
>>> def ifexp(x: 1 if y else 0): ...
>>> get_annotations(ifexp, format=Format.STRING)
{'x': '1'}
```

---
Source: Python documentation, https://docs.python.org/3/library/annotationlib.html. Licence: PSF License 2, examples 0BSD.
