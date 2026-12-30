# faulthandler --- Dump the Python traceback: Dumping the C stack

New in version 3.14

**`dump_c_stack(file=sys.stderr)`**

   Dump the C stack trace of the current thread into *file*.

   If the Python build does not support it or the operating system
   does not provide a stack trace, then this prints an error in place
   of a dumped C stack.

### C Stack Compatibility

If the system does not support the C-level `backtrace(3)`
or `dladdr1(3)`, then C stack dumps will not work.
An error will be printed instead of the stack.

Additionally, some compilers do not support `CPython's`
implementation of C stack dumps. As a result, a different error may be printed
instead of the stack, even if the operating system supports dumping stacks.

**Note:**

   Dumping C stacks can be arbitrarily slow, depending on the DWARF level
   of the binaries in the call stack.

---
Source: Python documentation, https://docs.python.org/3/library/faulthandler.html. Licence: PSF License 2, examples 0BSD.
