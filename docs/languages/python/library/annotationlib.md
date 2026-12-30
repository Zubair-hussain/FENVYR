# annotationlib --- Functionality for introspecting annotations

**`annotationlib`**

New in version 3.14

**Source code:** `Lib/annotationlib.py`

   import annotationlib
   from annotationlib import *

--------------

The `annotationlib` module provides tools for introspecting
`annotations` on modules, classes, and functions.

Annotations are `lazily evaluated` and often contain
forward references to objects that are not yet defined when the annotation
is created. This module provides a set of low-level tools that can be used to retrieve annotations in a reliable way, even
in the presence of forward references and other edge cases.

This module supports retrieving annotations in three main formats
(see `Format`), each of which works best for different use cases:

* `Format.VALUE` evaluates the annotations and returns their value.
  This is most straightforward to work with, but it may raise errors,
  for example if the annotations contain references to undefined names.
* `Format.FORWARDREF` returns `ForwardRef` objects
  for annotations that cannot be resolved, allowing you to inspect the
  annotations without evaluating them. This is useful when you need to
  work with annotations that may contain unresolved forward references.
* `Format.STRING` returns the annotations as a string, similar
  to how it would appear in the source file. This is useful for documentation
  generators that want to display annotations in a readable way.

The `get_annotations` function is the main entry point for
retrieving annotations. Given a function, class, or module, it returns
an annotations dictionary in the requested format. This module also provides
functionality for working directly with the `annotate function`
that is used to evaluate annotations, such as `get_annotate_from_class_namespace`
and `call_annotate_function`, as well as the
`call_evaluate_function` function for working with
`evaluate functions`.

**Caution:**

   Most functionality in this module can execute arbitrary code; see
   `the security section` for more information.

**See also:**

   `649` proposed the current model for how annotations work in Python.

   `749` expanded on various aspects of `649` and introduced the
   `annotationlib` module.

   `annotations-howto` provides best practices for working with
   annotations.

   `typing-extensions` provides a backport of `get_annotations`
   that works on earlier versions of Python.

---
Source: Python documentation, https://docs.python.org/3/library/annotationlib.html. Licence: PSF License 2, examples 0BSD.
