# Profiling and tracing: Reference tracing

New in version 3.13

**`int (*PyRefTracer)(PyObject *, int event, void* data)`**

   The type of the trace function registered using `PyRefTracer_SetTracer`.
   The first parameter is a Python object that has been just created (when **event**
   is set to `PyRefTracer_CREATE`) or about to be destroyed (when **event**
   is set to `PyRefTracer_DESTROY`). The **data** argument is the opaque pointer
   that was provided when `PyRefTracer_SetTracer` was called.

   If a new tracing function is registered replacing the current one, a call to the
   trace function will be made with the object set to **NULL** and **event** set to
   `PyRefTracer_TRACKER_REMOVED`. This will happen just before the new
   function is registered.

New in version 3.13

**`int PyRefTracer_CREATE`**

   The value for the *event* parameter to `PyRefTracer` functions when a Python
   object has been created.

**`int PyRefTracer_DESTROY`**

   The value for the *event* parameter to `PyRefTracer` functions when a Python
   object has been destroyed.

**`int PyRefTracer_TRACKER_REMOVED`**

   The value for the *event* parameter to `PyRefTracer` functions when the
   current tracer is about to be replaced by a new one.

   New in version 3.14

**`int PyRefTracer_SetTracer(PyRefTracer tracer, void *data)`**

   Register a reference tracer function. The function will be called when a new
   Python object has been created or when an object is going to be destroyed. If
   **data** is provided it must be an opaque pointer that will be provided when
   the tracer function is called. Return `0` on success. Set an exception and
   return `-1` on error.

   Note that tracer functions **must not** create Python objects inside or
   otherwise the call will be re-entrant. The tracer also **must not** clear
   any existing exception or set an exception.  A `thread state` will be active
   every time the tracer function is called.

   There must be an `attached thread state` when calling this function.

   If another tracer function was already registered, the old function will be
   called with **event** set to `PyRefTracer_TRACKER_REMOVED` just before
   the new function is registered.

New in version 3.13

**`PyRefTracer PyRefTracer_GetTracer(void** data)`**

   Get the registered reference tracer function and the value of the opaque data
   pointer that was registered when `PyRefTracer_SetTracer` was called.
   If no tracer was registered this function will return NULL and will set the
   **data** pointer to NULL.

   There must be an `attached thread state` when calling this function.

New in version 3.13

---
Source: Python documentation, https://docs.python.org/3/c-api/profiling.html. Licence: PSF License 2, examples 0BSD.
