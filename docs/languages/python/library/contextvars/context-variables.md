# contextvars --- Context Variables: Context Variables

**`ContextVar(name, [*, default])`**

   This class is used to declare a new Context Variable, e.g.:

```python
var: ContextVar[int] = ContextVar('var', default=42)
```

   The required *name* parameter is used for introspection and debug
   purposes.

   The optional keyword-only *default* parameter is returned by
   `ContextVar.get` when no value for the variable is found
   in the current context.

   **Important:** Context Variables should be created at the top module
   level and never in closures.  `Context` objects hold strong
   references to context variables which prevents context variables
   from being properly garbage collected.

   `ContextVar`\s are `generic` over the type of
   their contained value.

   **`ContextVar.name`**

      The name of the variable.  This is a read-only property.

      New in version 3.7.1

   **`get([default])`**

      Return a value for the context variable for the current context.

      If there is no value for the variable in the current context,
      the method will:

      * return the value of the *default* argument of the method,
        if provided; or

      * return the default value for the context variable,
        if it was created with one; or

      * raise a `LookupError`.

   **`set(value)`**

      Call to set a new value for the context variable in the current
      context.

      The required *value* argument is the new value for the context
      variable.

      Returns a `contextvars.Token` object that can be used
      to restore the variable to its previous value via the
      `ContextVar.reset` method.

      For convenience, the token object can be used as a context manager
      to avoid calling `ContextVar.reset` manually:

```python
var = ContextVar('var', default='default value')

with var.set('new value'):
    assert var.get() == 'new value'

assert var.get() == 'default value'
```

      It is a shorthand for:

```python
var = ContextVar('var', default='default value')

token = var.set('new value')
try:
    assert var.get() == 'new value'
finally:
    var.reset(token)

assert var.get() == 'default value'
```

      New in version 3.14

         Added support for using tokens as context managers.

   **`reset(token)`**

      Reset the context variable to the value it had before the
      `ContextVar.set` that created the *token* was used.

      For example:

```python
var = ContextVar('var')

token = var.set('new value')
# code that uses 'var'; var.get() returns 'new value'.
var.reset(token)

# After the reset call the var has no value again, so
# var.get() would raise a LookupError.
```

      The same *token* cannot be used twice.

**`Token`**

   *Token* objects are returned by the `ContextVar.set` method.
   They can be passed to the `ContextVar.reset` method to revert
   the value of the variable to what it was before the corresponding
   *set*. A single token cannot reset a context variable more than once.

   Tokens support the `context manager protocol`
   to automatically reset context variables. See `ContextVar.set`.

   Tokens are `generic` over the same type as the
   `ContextVar` which created them.

   New in version 3.14

      Added support for usage as a context manager.

   **`Token.var`**

      A read-only property.  Points to the `ContextVar` object
      that created the token.

   **`Token.old_value`**

      A read-only property.  Set to the value the variable had before
      the `ContextVar.set` method call that created the token.
      It points to `Token.MISSING` if the variable was not set
      before the call.

   **`Token.MISSING`**

      A marker object used by `Token.old_value`.

---
Source: Python documentation, https://docs.python.org/3/library/contextvars.html. Licence: PSF License 2, examples 0BSD.
