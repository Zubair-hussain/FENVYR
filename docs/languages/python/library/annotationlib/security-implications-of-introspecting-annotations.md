# annotationlib --- Functionality for introspecting annotations: Security implications of introspecting annotations

Much of the functionality in this module involves executing code related to annotations,
which can then do arbitrary things. For example,
`get_annotations` may call an arbitrary `annotate function`, and
`ForwardRef.evaluate` may call `eval` on an arbitrary string. Code contained
in an annotation might make arbitrary system calls, enter an infinite loop, or perform any
other operation. This is also true for any access of the `object.__annotations__` attribute,
and for various functions in the `typing` module that work with annotations, such as
`typing.get_type_hints`.

Any security issue arising from this also applies immediately after importing
code that may contain untrusted annotations: importing code can always cause arbitrary operations
to be performed. However, it is unsafe to accept strings or other input from an untrusted source and
pass them to any of the APIs for introspecting annotations, for example by editing an
`__annotations__` dictionary or directly creating a `ForwardRef` object.

---
Source: Python documentation, https://docs.python.org/3/library/annotationlib.html. Licence: PSF License 2, examples 0BSD.
