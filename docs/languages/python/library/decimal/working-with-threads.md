# decimal --- Decimal fixed-point and floating-point arithmetic: Working with threads

The `getcontext` function accesses a different `Context` object for
each thread.  Having separate thread contexts means that threads may make
changes (such as `getcontext().prec=10`) without interfering with other threads.

Likewise, the `setcontext` function automatically assigns its target to
the current thread.

If `setcontext` has not been called before `getcontext`, then
`getcontext` will automatically create a new context for use in the
current thread.  New context objects have default values set from the
`decimal.DefaultContext` object.

The `sys.flags.thread_inherit_context` flag affects the context for
new threads.  If the flag is false, new threads will start with an empty
context.  In this case, `getcontext` will create a new context object
when called and use the default values from *DefaultContext*.  If the flag
is true, new threads will start with a copy of context from the caller of
`threading.Thread.start`.

To control the defaults so that each thread will use the same values throughout
the application, directly modify the *DefaultContext* object. This should be
done *before* any threads are started so that there won't be a race condition
between threads calling `getcontext`. For example:

```python
# Set applicationwide defaults for all threads about to be launched
DefaultContext.prec = 12
DefaultContext.rounding = ROUND_DOWN
DefaultContext.traps = ExtendedContext.traps.copy()
DefaultContext.traps[InvalidOperation] = 1
setcontext(DefaultContext)

# Afterwards, the threads can be started
t1.start()
t2.start()
t3.start()
 . . .
```

---
Source: Python documentation, https://docs.python.org/3/library/decimal.html. Licence: PSF License 2, examples 0BSD.
