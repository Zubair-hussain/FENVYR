# sys.monitoring --- Execution event monitoring: Registering callback functions

**`register_callback(tool_id: int, event: int, func: Callable | None, /) -> Callable | None`**

   Registers the callable *func* for the *event* with the given *tool_id*

   If another callback was registered for the given *tool_id* and *event*,
   it is unregistered and returned.
   Otherwise `register_callback` returns `None`.

Functions can be unregistered by calling
`sys.monitoring.register_callback(tool_id, event, None)`.

Callback functions can be registered and unregistered at any time.

Callbacks are called only once regardless if the event is turned on both
globally and locally. As such, if an event could be turned on for both global
and local events by your code then the callback needs to be written to handle
either trigger.

### Callback function arguments

**`MISSING`**

   A special value that is passed to a callback function to indicate
   that there are no arguments to the call.

When an active event occurs, the registered callback function is called.
Callback functions returning an object other than `DISABLE` will have no effect.
Different events will provide the callback function with different arguments, as follows:

* `PY_START` and `PY_RESUME`:

```python
func(code: CodeType, instruction_offset: int) -> object
```

* `PY_RETURN` and `PY_YIELD`:

```python
func(code: CodeType, instruction_offset: int, retval: object) -> object
```

* `CALL`, `C_RAISE` and `C_RETURN`
  (*arg0* can be `MISSING` specifically):

```python
func(code: CodeType, instruction_offset: int, callable: object, arg0: object) -> object
```

  *code* represents the code object where the call is being made, while
  *callable* is the object that is about to be called (and thus
  triggered the event).
  If there are no arguments, *arg0* is set to `sys.monitoring.MISSING`.

  For instance methods, *callable* will be the function object as found on the
  class with *arg0* set to the instance (i.e. the `self` argument to the
  method).

* `RAISE`, `RERAISE`, `EXCEPTION_HANDLED`,
  `PY_UNWIND`, `PY_THROW` and `STOP_ITERATION`:

```python
func(code: CodeType, instruction_offset: int, exception: BaseException) -> object
```

* `LINE`:

```python
func(code: CodeType, line_number: int) -> object
```

* `BRANCH_LEFT`, `BRANCH_RIGHT` and `JUMP`:

```python
  func(code: CodeType, instruction_offset: int, destination_offset: int) -> object

Note that the *destination_offset* is where the code will next execute.
```

* `INSTRUCTION`:

```python
func(code: CodeType, instruction_offset: int) -> object
```

---
Source: Python documentation, https://docs.python.org/3/library/sys.monitoring.html. Licence: PSF License 2, examples 0BSD.
