# annotationlib --- Functionality for introspecting annotations: Limitations of the STRING format

The `Format.STRING` format is meant to approximate the source code
of the annotation, but the implementation strategy used means that it is not
always possible to recover the exact source code.

First, the stringifier of course cannot recover any information that is not present in
the compiled code, including comments, whitespace, parenthesization, and operations that
get simplified by the compiler.

Second, the stringifier can intercept almost all operations that involve names looked
up in some scope, but it cannot intercept operations that operate fully on constants.
As a corollary, this also means it is not safe to request the `STRING` format on
untrusted code: Python is powerful enough that it is possible to achieve arbitrary
code execution even with no access to any globals or builtins. For example:

```python
>>> def f(x: (1).__class__.__base__.__subclasses__()[-1].__init__.__builtins__["print"]("Hello world")): pass
...
>>> annotationlib.get_annotations(f, format=annotationlib.Format.STRING)
Hello world
{'x': 'None'}
```

**Note:**
   This particular example works as of the time of writing, but it relies on
   implementation details and is not guaranteed to work in the future.

Among the different kinds of expressions that exist in Python,
as represented by the `ast` module, some expressions are supported,
meaning that the `STRING` format can generally recover the original source code;
others are unsupported, meaning that they may result in incorrect output or an error.

The following are supported (sometimes with caveats):

* `ast.BinOp`
* `ast.UnaryOp`

  * `ast.Invert` (`~`), `ast.UAdd` (`+`), and `ast.USub` (`-`) are supported
  * `ast.Not` (`not`) is not supported

* `ast.Dict` (except when using `**` unpacking)
* `ast.Set`
* `ast.Compare`

  * `ast.Eq` and `ast.NotEq` are supported
  * `ast.Lt`, `ast.LtE`, `ast.Gt`, and `ast.GtE` are supported, but the operand may be flipped
  * `ast.Is`, `ast.IsNot`, `ast.In`, and `ast.NotIn` are not supported

* `ast.Call` (except when using `**` unpacking)
* `ast.Constant` (though not the exact representation of the constant; for example, escape
  sequences in strings are lost; hexadecimal numbers are converted to decimal)
* `ast.Attribute` (assuming the value is not a constant)
* `ast.Subscript` (assuming the value is not a constant)
* `ast.Starred` (`*` unpacking)
* `ast.Name`
* `ast.List`
* `ast.Tuple`
* `ast.Slice`

The following are unsupported, but throw an informative error when encountered by the
stringifier:

* `ast.FormattedValue` (f-strings; error is not detected if conversion specifiers like `r`
  are used)
* `ast.JoinedStr` (f-strings)

The following are unsupported and result in incorrect output:

* `ast.BoolOp` (`and` and `or`)
* `ast.IfExp`
* `ast.Lambda`
* `ast.ListComp`
* `ast.SetComp`
* `ast.DictComp`
* `ast.GeneratorExp`

The following are disallowed in annotation scopes and therefore not relevant:

* `ast.NamedExpr` (`:=`)
* `ast.Await`
* `ast.Yield`
* `ast.YieldFrom`

---
Source: Python documentation, https://docs.python.org/3/library/annotationlib.html. Licence: PSF License 2, examples 0BSD.
