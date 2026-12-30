# sys.monitoring --- Execution event monitoring: Events

The following events are supported:

   A conditional branch goes left.

   It is up to the tool to determine how to present "left" and "right" branches.
   There is no guarantee which branch is "left" and which is "right", except
   that it will be consistent for the duration of the program.

   A conditional branch goes right.

   A call in Python code (event occurs before the call).

   An exception raised from any callable, except for Python functions (event occurs after the exit).

   Return from any callable, except for Python functions (event occurs after the return).

   An exception is handled.

   A VM instruction is about to be executed.

   An unconditional jump in the control flow graph is made.

   An instruction is about to be executed that has a different line number from the preceding instruction.

   Resumption of a Python function (for generator and coroutine functions), except for `throw()` calls.

   Return from a Python function (occurs immediately before the return, the callee's frame will be on the stack).

   Start of a Python function (occurs immediately after the call, the callee's frame will be on the stack)

   A Python function is resumed by a `throw()` call.

   Exit from a Python function during exception unwinding. This includes exceptions raised directly within the
   function and that are allowed to continue to propagate.

   Yield from a Python function (occurs immediately before the yield, the callee's frame will be on the stack).

   An exception is raised, except those that cause a `STOP_ITERATION` event.

   An exception is re-raised, for example at the end of a `finally` block.

   An artificial `StopIteration` is raised; see the STOP_ITERATION event.

More events may be added in the future.

These events are attributes of the `sys.monitoring.events` namespace.
Each event is represented as a power-of-2 integer constant.
To define a set of events, simply bitwise OR the individual events together.
For example, to specify both `PY_RETURN` and `PY_START`
events, use the expression `PY_RETURN | PY_START`.

    An alias for `0` so users can do explicit comparisons like:

```python
if get_events(DEBUGGER_ID) == NO_EVENTS:
    ...
```

    Setting this event deactivates all events.

### Local events

Local events are associated with normal execution of the program and happen
at clearly defined locations. All local events can be disabled
per location. The local events are:

* `PY_START`
* `PY_RESUME`
* `PY_RETURN`
* `PY_YIELD`
* `CALL`
* `LINE`
* `INSTRUCTION`
* `JUMP`
* `BRANCH_LEFT`
* `BRANCH_RIGHT`
* `STOP_ITERATION`

### Deprecated event

* `BRANCH`

The `BRANCH` event is deprecated in 3.14.
Using `BRANCH_LEFT` and `BRANCH_RIGHT`
events will give much better performance as they can be disabled
independently.

### Ancillary events

Ancillary events can be monitored like other events, but are controlled
by another event:

* `C_RAISE`
* `C_RETURN`

The `C_RETURN` and `C_RAISE` events
are controlled by the `CALL` event.
`C_RETURN` and `C_RAISE` events will only be
seen if the corresponding `CALL` event is being monitored.

### Other events

Other events are not necessarily tied to a specific location in the
program and cannot be individually disabled per location.

The other events that can be monitored are:

* `PY_THROW`
* `PY_UNWIND`
* `RAISE`
* `EXCEPTION_HANDLED`
* `RERAISE`

Changed in version 3.15
   Other events can now be turned on and disabled on a per code object
   basis. Returning `DISABLE` from a callback disables the event
   for the entire code object (for the current tool).

### The STOP_ITERATION event

`PEP 380`
specifies that a `StopIteration` exception is raised when returning a value
from a generator or coroutine. However, this is a very inefficient way to
return a value, so some Python implementations, notably CPython 3.12+, do not
raise an exception unless it would be visible to other code.

To allow tools to monitor for real exceptions without slowing down generators
and coroutines, the `STOP_ITERATION` event is provided.
`STOP_ITERATION` can be locally disabled.

Note that the `STOP_ITERATION` event and the
`RAISE` event for a `StopIteration` exception are
equivalent, and are treated as interchangeable when generating events.
Implementations will favor `STOP_ITERATION` for performance
reasons, but may generate a `RAISE` event with a
`StopIteration`.

---
Source: Python documentation, https://docs.python.org/3/library/sys.monitoring.html. Licence: PSF License 2, examples 0BSD.
