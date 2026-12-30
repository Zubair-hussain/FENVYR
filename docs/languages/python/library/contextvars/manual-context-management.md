# contextvars --- Context Variables: Manual Context Management

**`copy_context()`**

   Returns a copy of the current `contextvars.Context` object.

   The following snippet gets a copy of the current context and prints
   all variables and their values that are set in it:

```python
ctx: Context = copy_context()
print(list(ctx.items()))
```

   The function has an *O*\ (1) complexity, i.e. works equally fast for
   contexts with a few context variables and for contexts that have
   a lot of them.

**`Context()`**

   A mapping of `ContextVars` to their values.

   `Context()` creates an empty context with no values in it.
   To get a copy of the current context use the
   `contextvars.copy_context` function.

   Each thread has its own effective stack of `Context` objects.  The
   `current context` is the `Context` object at the top of the
   current thread's stack.  All `Context` objects in the stacks are
   considered to be *entered*.

   *Entering* a context, which can be done by calling its `Context.run`
   method, makes the context the current context by pushing it onto the top of
   the current thread's context stack.

   *Exiting* from the current context, which can be done by returning from the
   callback passed to the `Context.run` method, restores the current
   context to what it was before the context was entered by popping the context
   off the top of the context stack.

   Since each thread has its own context stack, `ContextVar` objects
   behave in a similar fashion to `threading.local` when values are
   assigned in different threads.

   Attempting to enter an already entered context, including contexts entered in
   other threads, raises a `RuntimeError`.

   After exiting a context, it can later be re-entered (from any thread).

   Any changes to `ContextVar` values via the `ContextVar.set`
   method are recorded in the current context.  The `ContextVar.get`
   method returns the value associated with the current context.  Exiting a
   context effectively reverts any changes made to context variables while the
   context was entered (if needed, the values can be restored by re-entering the
   context).

   Context implements the `collections.abc.Mapping` interface.

   **`run(callable, *args, **kwargs)`**

      Enters the Context, executes `callable(*args, **kwargs)`, then exits the
      Context.  Returns *callable*'s return value, or propagates an exception if
      one occurred.

      Example:

```python
import contextvars

var = contextvars.ContextVar('var')
var.set('spam')
print(var.get())  # 'spam'

ctx = contextvars.copy_context()

def main():
    # 'var' was set to 'spam' before
    # calling 'copy_context()' and 'ctx.run(main)', so:
    print(var.get())  # 'spam'
    print(ctx[var])  # 'spam'

    var.set('ham')

    # Now, after setting 'var' to 'ham':
    print(var.get())  # 'ham'
    print(ctx[var])  # 'ham'

# Any changes that the 'main' function makes to 'var'
# will be contained in 'ctx'.
ctx.run(main)

# The 'main()' function was run in the 'ctx' context,
# so changes to 'var' are contained in it:
print(ctx[var])  # 'ham'

# However, outside of 'ctx', 'var' is still set to 'spam':
print(var.get())  # 'spam'
```

         :hide:

         spam
         spam
         spam
         ham
         ham
         ham
         spam

   **`copy()`**

      Return a shallow copy of the context object.

   **`var in context`**

      Return `True` if the *context* has a value for *var* set;
      return `False` otherwise.

   **`context[var]`**

      Return the value of the *var* `ContextVar` variable.
      If the variable is not set in the context object, a
      `KeyError` is raised.

   **`get(var, [default])`**

      Return the value for *var* if *var* has the value in the context
      object.  Return *default* otherwise.  If *default* is not given,
      return `None`.

   **`iter(context)`**

      Return an iterator over the variables stored in the context
      object.

   **`len(proxy)`**

      Return the number of variables set in the context object.

   **`keys()`**

      Return a list of all variables in the context object.

   **`values()`**

      Return a list of all variables' values in the context object.

   **`items()`**

      Return a list of 2-tuples containing all variables and their
      values in the context object.

---
Source: Python documentation, https://docs.python.org/3/library/contextvars.html. Licence: PSF License 2, examples 0BSD.
