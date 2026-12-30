# contextvars --- Context Variables

**`contextvars`**

--------------

This module provides APIs to manage, store, and access context-local
state.  The `contextvars.ContextVar` class is used to declare
and work with *Context Variables*.  The `contextvars.copy_context`
function and the `contextvars.Context` class should be used to
manage the current context in asynchronous frameworks.

Context managers that have state should use Context Variables
instead of `threading.local` to prevent their state from
bleeding to other code unexpectedly, when used in concurrent code.

See also `567` for additional details.

New in version 3.7

---
Source: Python documentation, https://docs.python.org/3/library/contextvars.html. Licence: PSF License 2, examples 0BSD.
