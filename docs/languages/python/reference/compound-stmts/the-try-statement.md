# Compound statements: The try statement

The `try` statement specifies exception handlers and/or cleanup code
for a group of statements:

```python
try_stmt: `try1_stmt` | `try2_stmt` | `try3_stmt`
try1_stmt: "try" ":" `suite`
         : ("except" [`expression` ["as" `identifier`]] ":" `suite`)+
         : ["else" ":" `suite`]
         : ["finally" ":" `suite`]
try2_stmt: "try" ":" `suite`
         : ("except" "*" `expression` ["as" `identifier`] ":" `suite`)+
         : ["else" ":" `suite`]
         : ["finally" ":" `suite`]
try3_stmt: "try" ":" `suite`
         : "finally" ":" `suite`
```

Additional information on exceptions can be found in section `exceptions`,
and information on using the `raise` statement to generate exceptions
may be found in section `raise`.

Changed in version 3.14
   Support for optionally dropping grouping parentheses when using multiple exception types. See `758`.

### `except` clause

The `except` clause(s) specify one or more exception handlers. When no
exception occurs in the `try` clause, no exception handler is executed.
When an exception occurs in the `try` suite, a search for an exception
handler is started. This search inspects the `except` clauses in turn
until one is found that matches the exception.
An expression-less `except` clause, if present, must be last;
it matches any exception.

For an `except` clause with an expression, the
expression must evaluate to an exception type or a tuple of exception types. Parentheses
can be dropped if multiple exception types are provided and the `as` clause is not used.
The raised exception matches an `except` clause whose expression evaluates
to the class or a `non-virtual base class` of the exception object,
or to a tuple that contains such a class.

If no `except` clause matches the exception,
the search for an exception handler
continues in the surrounding code and on the invocation stack.  [#]_

If the evaluation of an expression
in the header of an `except` clause raises an exception,
the original search for a handler is canceled and a search starts for
the new exception in the surrounding code and on the call stack (it is treated
as if the entire `try` statement raised the exception).

When a matching `except` clause is found,
the exception is assigned to the target
specified after the `as` keyword in that `except` clause,
if present, and the `except` clause's suite is executed.
All `except` clauses must have an executable block.
When the end of this block is reached, execution continues
normally after the entire `try` statement.
(This means that if two nested handlers exist for the same exception,
and the exception occurs in the `try` clause of the inner handler,
the outer handler will not handle the exception.)

When an exception has been assigned using `as target`, it is cleared at the
end of the `except` clause.  This is as if:

```python
except E as N:
    foo
```

was translated to:

```python
except E as N:
    try:
        foo
    finally:
        del N
```

This means the exception must be assigned to a different name to be able to
refer to it after the `except` clause.
Exceptions are cleared because with the
traceback attached to them, they form a reference cycle with the stack frame,
keeping all locals in that frame alive until the next garbage collection occurs.

Before an `except` clause's suite is executed,
the exception is stored in the `sys` module, where it can be accessed
from within the body of the `except` clause by calling
`sys.exception`. When leaving an exception handler, the exception
stored in the `sys` module is reset to its previous value:

```python
>>> print(sys.exception())
None
>>> try:
...     raise TypeError
... except:
...     print(repr(sys.exception()))
...     try:
...          raise ValueError
...     except:
...         print(repr(sys.exception()))
...     print(repr(sys.exception()))
...
TypeError()
ValueError()
TypeError()
>>> print(sys.exception())
None
```

### `except*` clause

The `except*` clause(s) specify one or more handlers for groups of
exceptions (`BaseExceptionGroup` instances). A `try` statement
can have either `except` or `except*` clauses, but not both.
The exception type for matching is mandatory in the case of `except*`,
so `except*:` is a syntax error. The type is interpreted as in the case of
`except`, but matching is performed on the exceptions contained in the
group that is being handled. A `TypeError` is raised if a matching
type is a subclass of `BaseExceptionGroup`, because that would have
ambiguous semantics.

When an exception group is raised in the try block, each `except*`
clause splits (see `BaseExceptionGroup.split`) it into the subgroups
of matching and non-matching exceptions. If the matching subgroup is not empty,
it becomes the handled exception (the value returned from `sys.exception`)
and assigned to the target of the `except*` clause (if there is one).
Then, the body of the `except*` clause executes. If the non-matching
subgroup is not empty, it is processed by the next `except*` in the
same manner. This continues until all exceptions in the group have been matched,
or the last `except*` clause has run.

After all `except*` clauses execute, the group of unhandled exceptions
is merged with any exceptions that were raised or re-raised from within
`except*` clauses. This merged exception group propagates on:

```python
>>> try:
...     raise ExceptionGroup("eg",
...         [ValueError(1), TypeError(2), OSError(3), OSError(4)])
... except* TypeError as e:
...     print(f'caught {type(e)} with nested {e.exceptions}')
... except* OSError as e:
...     print(f'caught {type(e)} with nested {e.exceptions}')
...
caught <class 'ExceptionGroup'> with nested (TypeError(2),)
caught <class 'ExceptionGroup'> with nested (OSError(3), OSError(4))
  + Exception Group Traceback (most recent call last):
  |   File "<doctest default[0]>", line 2, in <module>
  |     raise ExceptionGroup("eg",
  |         [ValueError(1), TypeError(2), OSError(3), OSError(4)])
  | ExceptionGroup: eg (1 sub-exception)
  +-+---------------- 1 ----------------
    | ValueError: 1
    +------------------------------------
```

If the exception raised from the `try` block is not an exception group
and its type matches one of the `except*` clauses, it is caught and
wrapped by an exception group with an empty message string. This ensures that the
type of the target `e` is consistently `BaseExceptionGroup`:

```python
>>> try:
...     raise BlockingIOError
... except* BlockingIOError as e:
...     print(repr(e))
...
ExceptionGroup('', (BlockingIOError(),))
```

`break`, `continue` and `return`
cannot appear in an `except*` clause.

### `else` clause

The optional `else` clause is executed if the control flow leaves the
`try` suite, no exception was raised, and no `return`,
`continue`, or `break` statement was executed.  Exceptions in
the `else` clause are not handled by the preceding `except`
clauses.

### `finally` clause

If `finally` is present, it specifies a 'cleanup' handler.  The
`try` clause is executed, including any `except`
and `else` clauses.
If an exception occurs in any of the clauses and is not handled,
the exception is temporarily saved.
The `finally` clause is executed.  If there is a saved exception
it is re-raised at the end of the `finally` clause.
If the `finally` clause raises another exception, the saved exception
is set as the context of the new exception.
If the `finally` clause executes a `return`, `break`
or `continue` statement, the saved exception is discarded. For example,
this function returns 42.

```python
def f():
    try:
        1/0
    finally:
        return 42
```

The exception information is not available to the program during execution of
the `finally` clause.

When a `return`, `break` or `continue` statement is
executed in the `try` suite of a `try`...\ `finally`
statement, the `finally` clause is also executed 'on the way out.'

The return value of a function is determined by the last `return`
statement executed.  Since the `finally` clause always executes, a
`return` statement executed in the `finally` clause will
always be the last one executed. The following function returns 'finally'.

```python
def foo():
    try:
        return 'try'
    finally:
        return 'finally'
```

Changed in version 3.8
   Prior to Python 3.8, a `continue` statement was illegal in the
   `finally` clause due to a problem with the implementation.

Changed in version 3.14
   The compiler emits a `SyntaxWarning` when a `return`,
   `break` or `continue` appears in a `finally`
   block (see `765`).

---
Source: Python documentation, https://docs.python.org/3/reference/compound_stmts.html. Licence: PSF License 2, examples 0BSD.
