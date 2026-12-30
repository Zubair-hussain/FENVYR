# dis --- Disassembler for Python bytecode: Bytecode analysis

New in version 3.4

The bytecode analysis API allows pieces of Python code to be wrapped in a
`Bytecode` object that provides easy access to details of the compiled
code.

**`Bytecode(x, *, first_line=None, current_offset=None,\`**

                    show_caches=False, adaptive=False, show_offsets=False,\
                    show_positions=False, show_jit=False)

   Analyse the bytecode corresponding to a function, generator, asynchronous
   generator, coroutine, method, string of source code, or a code object (as
   returned by `compile`).

   This is a convenience wrapper around many of the functions listed below, most
   notably `get_instructions`, as iterating over a `Bytecode`
   instance yields the bytecode operations as `Instruction` instances.

   If *first_line* is not `None`, it indicates the line number that should be
   reported for the first source line in the disassembled code.  Otherwise, the
   source line information (if any) is taken directly from the disassembled code
   object.

   If *current_offset* is not `None`, it refers to an instruction offset in the
   disassembled code. Setting this means `.dis` will display a "current
   instruction" marker against the specified opcode.

   If *show_caches* is `True`, `.dis` will display inline cache
   entries used by the interpreter to specialize the bytecode.

   If *adaptive* is `True`, `.dis` will display specialized bytecode
   that may be different from the original bytecode.

   If *show_offsets* is `True`, `.dis` will include instruction
   offsets in the output.

   If *show_positions* is `True`, `.dis` will include instruction
   source code positions in the output.

   If *show_jit* is `True`, `.dis` will show `ENTER_EXECUTOR`
   instructions, which mark JIT entry points and are hidden by default.

   **`from_traceback(tb, *, show_caches=False)`**

      Construct a `Bytecode` instance from the given traceback, setting
      *current_offset* to the instruction responsible for the exception.

   **`codeobj`**

      The compiled code object.

   **`first_line`**

      The first source line of the code object (if available)

   **`dis()`**

      Return a formatted view of the bytecode operations (the same as printed by
      `dis.dis`, but returned as a multi-line string).

   **`info()`**

      Return a formatted multi-line string with detailed information about the
      code object, like `code_info`.

   Changed in version 3.7
      This can now handle coroutine and asynchronous generator objects.

   Changed in version 3.11
      Added the *show_caches* and *adaptive* parameters.

   Changed in version 3.13
      Added the *show_offsets* parameter

   Changed in version 3.14
      Added the *show_positions* parameter.

   Changed in version 3.16
      Added the *show_jit* parameter.

Example:

```python
>>> bytecode = dis.Bytecode(myfunc)
>>> for instr in bytecode:
...     print(instr.opname)
...
RESUME
LOAD_GLOBAL
LOAD_FAST_BORROW
CALL
RETURN_VALUE
```

---
Source: Python documentation, https://docs.python.org/3/library/dis.html. Licence: PSF License 2, examples 0BSD.
