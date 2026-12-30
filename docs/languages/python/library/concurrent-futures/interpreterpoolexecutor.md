# concurrent.futures --- Launching parallel tasks: InterpreterPoolExecutor

New in version 3.14

The `InterpreterPoolExecutor` class uses a pool of interpreters
to execute calls asynchronously.  It is a `ThreadPoolExecutor`
subclass, which means each worker is running in its own thread.
The difference here is that each worker has its own interpreter,
and runs each task using that interpreter.

The biggest benefit to using interpreters instead of only threads
is true multi-core parallelism.  Each interpreter has its own
`Global Interpreter Lock`, so code
running in one interpreter can run on one CPU core, while code in
another interpreter runs unblocked on a different core.

The tradeoff is that writing concurrent code for use with multiple
interpreters can take extra effort.  However, this is because it
forces you to be deliberate about how and when interpreters interact,
and to be explicit about what data is shared between interpreters.
This results in several benefits that help balance the extra effort,
including true multi-core parallelism,  For example, code written
this way can make it easier to reason about concurrency.  Another
major benefit is that you don't have to deal with several of the
big pain points of using threads, like race conditions.

Each worker's interpreter is isolated from all the other interpreters.
"Isolated" means each interpreter has its own runtime state and
operates completely independently.  For example, if you redirect
`sys.stdout` in one interpreter, it will not be automatically
redirected to any other interpreter.  If you import a module in one
interpreter, it is not automatically imported in any other.  You
would need to import the module separately in interpreter where
you need it.  In fact, each module imported in an interpreter is
a completely separate object from the same module in a different
interpreter, including `sys`, `builtins`,
and even `__main__`.

Isolation means a mutable object, or other data, cannot be used
by more than one interpreter at the same time.  That effectively means
interpreters cannot actually share such objects or data.  Instead,
each interpreter must have its own copy, and you will have to
synchronize any changes between the copies manually.  Immutable
objects and data, like the builtin singletons, strings, and tuples
of immutable objects, don't have these limitations.

Communicating and synchronizing between interpreters is most effectively
done using dedicated tools, like those proposed in `734`.  One less
efficient alternative is to serialize with `pickle` and then send
the bytes over a shared `socket` or
`pipe`.

**`InterpreterPoolExecutor(max_workers=None, thread_name_prefix='', \`**

                                   initializer=None, initargs=())

   A `ThreadPoolExecutor` subclass that executes calls asynchronously
   using a pool of at most *max_workers* threads.  Each thread runs
   tasks in its own interpreter.  The worker interpreters are isolated
   from each other, which means each has its own runtime state and that
   they can't share any mutable objects or other data.  Each interpreter
   has its own `Global Interpreter Lock`,
   which means code run with this executor has true multi-core parallelism.

   The optional *initializer* and *initargs* arguments have the same
   meaning as for `ThreadPoolExecutor`: the initializer is run
   when each worker is created, though in this case it is run in
   the worker's interpreter.  The executor serializes the *initializer*
   and *initargs* using `pickle` when sending them to the worker's
   interpreter.

   **Note:**
      The executor may replace uncaught exceptions from *initializer*
      with `concurrent.interpreters.ExecutionFailed`.

   Other caveats from parent `ThreadPoolExecutor` apply here.

`Executor.submit` and `Executor.map` work like normal,
except the worker serializes the callable and arguments using
`pickle` when sending them to its interpreter.  The worker
likewise serializes the return value when sending it back.

When a worker's current task raises an uncaught exception, the worker
always tries to preserve the exception as-is.  If that is successful
then it also sets the `__cause__` to a corresponding
`concurrent.interpreters.ExecutionFailed`
instance, which contains a summary of the original exception.
In the uncommon case that the worker is not able to preserve the
original as-is then it directly preserves the corresponding
`concurrent.interpreters.ExecutionFailed`
instance instead.

---
Source: Python documentation, https://docs.python.org/3/library/concurrent.futures.html. Licence: PSF License 2, examples 0BSD.
