# Synchronization primitives: Python critical section API

The critical section API provides a deadlock avoidance layer on top of
per-object locks for `free-threaded` CPython.  They are
intended to replace reliance on the `global interpreter lock`, and are
no-ops in versions of Python with the global interpreter lock.

Critical sections are intended to be used for custom types implemented
in C-API extensions. They should generally not be used with built-in types like
`list` and `dict` because their public C-APIs
already use critical sections internally, with the notable
exception of `PyDict_Next`, which requires critical section
to be acquired externally.

Critical sections avoid deadlocks by implicitly suspending active critical
sections, hence, they do not provide exclusive access such as provided by
traditional locks like `PyMutex`.  When a critical section is started,
the per-object lock for the object is acquired. If the code executed inside the
critical section calls C-API functions then it can suspend the critical section thereby
releasing the per-object lock, so other threads can acquire the per-object lock
for the same object.

Variants that accept `PyMutex` pointers rather than Python objects are also
available. Use these variants to start a critical section in a situation where
there is no `PyObject` -- for example, when working with a C type that
does not extend or wrap `PyObject` but still needs to call into the C
API in a manner that might lead to deadlocks.

**Note:**

   Operations that need to lock two objects at once must use
   `Py_BEGIN_CRITICAL_SECTION2`.  You *cannot* use nested critical
   sections to lock more than one object at once, because the inner critical
   section may suspend the outer critical sections.  This API does not provide
   a way to lock more than two objects at once.

Example usage:

```python
static PyObject *
set_field(MyObject *self, PyObject *value)
{
   Py_BEGIN_CRITICAL_SECTION(self);
   Py_SETREF(self->field, Py_XNewRef(value));
   Py_END_CRITICAL_SECTION();
   Py_RETURN_NONE;
}
```

In the above example, `Py_SETREF` calls `Py_DECREF`, which
can call arbitrary code through an object's deallocation function.  The critical
section API avoids potential deadlocks due to reentrancy and lock ordering
by allowing the runtime to temporarily suspend the critical section if the
code triggered by the finalizer blocks and calls `PyEval_SaveThread`.

**`Py_BEGIN_CRITICAL_SECTION(op)`**

   Acquires the per-object lock for the object *op* and begins a
   critical section.

   In the free-threaded build, and when building for the
   `Stable ABI`, this macro expands to:

```python
{
    PyCriticalSection _py_cs;
    PyCriticalSection_Begin(&_py_cs, (PyObject*)(op))
```

   In the default build, this macro expands to `{`.

   New in version 3.13

**`Py_BEGIN_CRITICAL_SECTION_MUTEX(m)`**

   Locks the mutex *m* and begins a critical section.

   In the free-threaded build, this macro expands to:

```python
{
     PyCriticalSection _py_cs;
     PyCriticalSection_BeginMutex(&_py_cs, m)
```

   Note that unlike `Py_BEGIN_CRITICAL_SECTION`, there is no cast for
   the argument of the macro - it must be a `PyMutex` pointer.

   On the default build, this macro expands to `{`.

   New in version 3.14

**`Py_END_CRITICAL_SECTION()`**

   Ends the critical section and releases the per-object lock.

   In the free-threaded build, and when building for the
   `Stable ABI`, this macro expands to:

```python
    PyCriticalSection_End(&_py_cs);
}
```

   In the default build, this macro expands to `}`.

   New in version 3.13

**`Py_BEGIN_CRITICAL_SECTION2(a, b)`**

   Acquires the per-object locks for the objects *a* and *b* and begins a
   critical section.  The locks are acquired in a consistent order (lowest
   address first) to avoid lock ordering deadlocks.

   In the free-threaded build, this macro expands to:

```python
{
    PyCriticalSection2 _py_cs2;
    PyCriticalSection2_Begin(&_py_cs2, (PyObject*)(a), (PyObject*)(b))
```

   In the default build, this macro expands to `{`.

   New in version 3.13

**`Py_BEGIN_CRITICAL_SECTION2_MUTEX(m1, m2)`**

   Locks the mutexes *m1* and *m2* and begins a critical section.

   In the free-threaded build, and when building for the
   `Stable ABI`, this macro expands to:

```python
{
     PyCriticalSection2 _py_cs2;
     PyCriticalSection2_BeginMutex(&_py_cs2, m1, m2)
```

   Note that unlike `Py_BEGIN_CRITICAL_SECTION2`, there is no cast for
   the arguments of the macro - they must be `PyMutex` pointers.

   On the default build, this macro expands to `{`.

   New in version 3.14

**`Py_END_CRITICAL_SECTION2()`**

   Ends the critical section and releases the per-object locks.

   In the free-threaded build, and when building for the
   `Stable ABI`, this macro expands to:

```python
    PyCriticalSection2_End(&_py_cs2);
}
```

   In the default build, this macro expands to `}`.

   New in version 3.13

### Low-level critical section API

The following functions and structs are exposed for cases where C macros
are not available.

**`void PyCriticalSection_Begin(PyCriticalSection *c, PyObject *op)`**

                void PyCriticalSection_End(PyCriticalSection *c)
                void PyCriticalSection2_Begin(PyCriticalSection2 *c, PyObject *a, PyObject *b)
                void PyCriticalSection2_End(PyCriticalSection2 *c);

   To be used only as in the macro expansions
   listed `earlier in this section`.

   In non-`free-threaded` builds of CPython, these
   functions do nothing.

   New in version 3.13

**`PyCriticalSection`**

            PyCriticalSection2

   To be used only as in the macro expansions
   listed `earlier in this section`.
   Note that the contents of the structures are private and their meaning may
   change in future Python versions.

   New in version 3.13

**`void PyCriticalSection_BeginMutex(PyCriticalSection *c, PyMutex *m);`**

                void PyCriticalSection2_BeginMutex(PyCriticalSection2 *c, PyMutex *m1, PyMutex *m2);

   To be used only as in the macro expansions
   listed `earlier in this section`.

   In non-`free-threaded` builds of CPython, these
   functions do nothing.

   New in version 3.14

---
Source: Python documentation, https://docs.python.org/3/c-api/synchronization.html. Licence: PSF License 2, examples 0BSD.
