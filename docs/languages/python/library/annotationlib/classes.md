# annotationlib --- Functionality for introspecting annotations: Classes

**`Format`**

   An `enum.IntEnum` describing the formats in which annotations
   can be returned. Members of the enum, or their equivalent integer values,
   can be passed to `get_annotations` and other functions in this
   module, as well as to `object.__annotate__` functions.

   **`VALUE`**

      :value: 1

      Values are the result of evaluating the annotation expressions.

   **`VALUE_WITH_FAKE_GLOBALS`**

      :value: 2

      Special value used to signal that an annotate function is being
      evaluated in a special environment with fake globals. When passed this
      value, annotate functions should either return the same value as for
      the `Format.VALUE` format, or raise `NotImplementedError`
      to signal that they do not support execution in this environment.
      This format is only used internally and should not be passed to
      the functions in this module.

   **`FORWARDREF`**

      :value: 3

      Values are real annotation values (as per `Format.VALUE` format)
      for defined values, and `ForwardRef` proxies for undefined
      values. Real objects may contain references to `ForwardRef`
      proxy objects.

   **`STRING`**

      :value: 4

      Values are the text string of the annotation as it appears in the
      source code, up to modifications including, but not restricted to,
      whitespace normalizations and constant values optimizations.

      The exact values of these strings may change in future versions of Python.

   New in version 3.14

**`ForwardRef`**

   A proxy object for forward references in annotations.

   Instances of this class are returned when the `Format.FORWARDREF`
   format is used and annotations contain a name that cannot be resolved.
   This can happen when a forward reference is used in an annotation, such as
   when a class is referenced before it is defined.

   **`__forward_arg__`**

      A string containing the code that was evaluated to produce the
      `ForwardRef`. The string may not be exactly equivalent
      to the original source.

   **`evaluate(*, owner=None, globals=None, locals=None, type_params=None, format=Format.VALUE)`**

      Evaluate the forward reference, returning its value.

      If the *format* argument is `Format.VALUE` (the default),
      this method may throw an exception, such as `NameError`, if the forward
      reference refers to a name that cannot be resolved. The arguments to this
      method can be used to provide bindings for names that would otherwise
      be undefined. If the *format* argument is `Format.FORWARDREF`,
      the method will never throw an exception, but may return a `ForwardRef`
      instance. For example, if the forward reference object contains the code
      `list[undefined]`, where `undefined` is a name that is not defined,
      evaluating it with the `Format.FORWARDREF` format will return
      `list[ForwardRef('undefined')]`. If the *format* argument is
      `Format.STRING`, the method will return `ForwardRef.__forward_arg__`.

      The *owner* parameter provides the preferred mechanism for passing scope
      information to this method. The owner of a `ForwardRef` is the
      object that contains the annotation from which the `ForwardRef`
      derives, such as a module object, type object, or function object.

      The *globals*, *locals*, and *type_params* parameters provide a more precise
      mechanism for influencing the names that are available when the `ForwardRef`
      is evaluated. *globals* and *locals* are passed to `eval`, representing
      the global and local namespaces in which the name is evaluated.
      The *type_params* parameter is relevant for objects created using the native
      syntax for `generic classes` and `functions`.
      It is a tuple of `type parameters` that are in scope
      while the forward reference is being evaluated. For example, if evaluating a
      `ForwardRef` retrieved from an annotation found in the class namespace
      of a generic class `C`, *type_params* should be set to `C.__type_params__`.

      `ForwardRef` instances returned by `get_annotations`
      retain references to information about the scope they originated from,
      so calling this method with no further arguments may be sufficient to
      evaluate such objects. `ForwardRef` instances created by other
      means may not have any information about their scope, so passing
      arguments to this method may be necessary to evaluate them successfully.

      If no *owner*, *globals*, *locals*, or *type_params* are provided and the
      `ForwardRef` does not contain information about its origin,
      empty globals and locals dictionaries are used.

   New in version 3.14

---
Source: Python documentation, https://docs.python.org/3/library/annotationlib.html. Licence: PSF License 2, examples 0BSD.
