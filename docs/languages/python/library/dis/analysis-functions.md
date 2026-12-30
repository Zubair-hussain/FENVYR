# dis --- Disassembler for Python bytecode: Analysis functions

The `dis` module also defines the following analysis functions that convert
the input directly to the desired output. They can be useful if only a single
operation is being performed, so the intermediate analysis object isn't useful:

**`code_info(x)`**

   Return a formatted multi-line string with detailed code object information
   for the supplied function, generator, asynchronous generator, coroutine,
   method, source code string or code object.

   Note that the exact contents of code info strings are highly implementation
   dependent and they may change arbitrarily across Python VMs or Python
   releases.

   New in version 3.2

   Changed in version 3.7
      This can now handle coroutine and asynchronous generator objects.

**`show_code(x, *, file=None)`**

   Print detailed code object information for the supplied function, method,
   source code string or code object to *file* (or `sys.stdout` if *file*
   is not specified).

   This is a convenient shorthand for `print(code_info(x), file=file)`,
   intended for interactive exploration at the interpreter prompt.

   New in version 3.2

   Changed in version 3.4
      Added *file* parameter.

**`dis(x=None, *, file=None, depth=None, show_caches=False,\`**

                  adaptive=False, show_offsets=False, show_positions=False,\
                  show_jit=False)

   Disassemble the *x* object.  *x* can denote either a module, a class, a
   method, a function, a generator, an asynchronous generator, a coroutine,
   a code object, a string of source code or a byte sequence of raw bytecode.
   For a module, it disassembles all functions. For a class, it disassembles
   all methods (including class and static methods). For a code object or
   sequence of raw bytecode, it prints one line per bytecode instruction.
   It also recursively disassembles nested code objects. These can include
   generator expressions, nested functions, the bodies of nested classes,
   and the code objects used for `annotation scopes`.
   Strings are first compiled to code objects with the `compile`
   built-in function before being disassembled.  If no object is provided, this
   function disassembles the last traceback.

   The disassembly is written as text to the supplied *file* argument if
   provided and to `sys.stdout` otherwise.

   The maximal depth of recursion is limited by *depth* unless it is `None`.
   `depth=0` means no recursion.

   If *show_caches* is `True`, this function will display inline cache
   entries used by the interpreter to specialize the bytecode.

   If *adaptive* is `True`, this function will display specialized bytecode
   that may be different from the original bytecode.

   If *show_jit* is `True`, this function will show `ENTER_EXECUTOR`
   instructions, which mark JIT entry points and are hidden by default.

   Changed in version 3.4
      Added *file* parameter.

   Changed in version 3.7
      Implemented recursive disassembling and added *depth* parameter.

   Changed in version 3.7
      This can now handle coroutine and asynchronous generator objects.

   Changed in version 3.11
      Added the *show_caches* and *adaptive* parameters.

   Changed in version 3.13
      Added the *show_offsets* parameter.

   Changed in version 3.14
      Added the *show_positions* parameter.

   Changed in version 3.16
      Added the *show_jit* parameter.

**`distb(tb=None, *, file=None, show_caches=False, adaptive=False,\`**

                    show_offsets=False, show_positions=False, show_jit=False)

   Disassemble the top-of-stack function of a traceback, using the last
   traceback if none was passed.  The instruction causing the exception is
   indicated.

   The disassembly is written as text to the supplied *file* argument if
   provided and to `sys.stdout` otherwise.

   Changed in version 3.4
      Added *file* parameter.

   Changed in version 3.11
      Added the *show_caches* and *adaptive* parameters.

   Changed in version 3.13
      Added the *show_offsets* parameter.

   Changed in version 3.14
      Added the *show_positions* parameter.

   Changed in version 3.16
      Added the *show_jit* parameter.

**`disassemble(code, lasti=-1, *, file=None, show_caches=False,\`**

                          adaptive=False, show_offsets=False, show_positions=False,\
                          show_jit=False)
              disco(code, lasti=-1, *, file=None, show_caches=False, adaptive=False,\
                    show_offsets=False, show_positions=False, show_jit=False)

   Disassemble a code object, indicating the last instruction if *lasti* was
   provided.  The output is divided in the following columns:

   #. the source code location of the instruction. Complete location information
      is shown if *show_positions* is true. Otherwise (the default) only the
      line number is displayed.
   #. the current instruction, indicated as `-->`,
   #. a labelled instruction, indicated with `>>`,
   #. the address of the instruction,
   #. the operation code name,
   #. operation parameters, and
   #. interpretation of the parameters in parentheses.

   The parameter interpretation recognizes local and global variable names,
   constant values, branch targets, and compare operators.

   The disassembly is written as text to the supplied *file* argument if
   provided and to `sys.stdout` otherwise.

   Changed in version 3.4
      Added *file* parameter.

   Changed in version 3.11
      Added the *show_caches* and *adaptive* parameters.

   Changed in version 3.13
      Added the *show_offsets* parameter.

   Changed in version 3.14
      Added the *show_positions* parameter.

   Changed in version 3.16
      Added the *show_jit* parameter.

**`get_instructions(x, *, first_line=None, show_caches=False, adaptive=False, show_jit=False)`**

   Return an iterator over the instructions in the supplied function, method,
   source code string or code object.

   The iterator generates a series of `Instruction` named tuples giving
   the details of each operation in the supplied code.

   If *first_line* is not `None`, it indicates the line number that should be
   reported for the first source line in the disassembled code.  Otherwise, the
   source line information (if any) is taken directly from the disassembled code
   object.

   The *adaptive* parameter works as it does in `dis.dis`.

   The *show_jit* parameter works as it does in `dis.dis`.

   New in version 3.4

   Changed in version 3.11
      Added the *show_caches* and *adaptive* parameters.

   Changed in version 3.13
      The *show_caches* parameter is deprecated and has no effect. The iterator
      generates the `Instruction` instances with the *cache_info*
      field populated (regardless of the value of *show_caches*) and it no longer
      generates separate items for the cache entries.

   Changed in version 3.16
      Added the *show_jit* parameter.

**`findlinestarts(code)`**

   This generator function uses the `codeobject.co_lines` method
   of the `code object` *code* to find the offsets which
   are starts of
   lines in the source code.  They are generated as `(offset, lineno)` pairs.

   Changed in version 3.6
      Line numbers can be decreasing. Before, they were always increasing.

   Changed in version 3.10
      The `626` `codeobject.co_lines` method is used instead of the
      `codeobject.co_firstlineno` and `codeobject.co_lnotab`
      attributes of the `code object`.

   Changed in version 3.13
      Line numbers can be `None` for bytecode that does not map to source lines.

**`findlabels(code)`**

   Detect all offsets in the raw compiled bytecode string *code* which are jump targets, and
   return a list of these offsets.

**`stack_effect(opcode, oparg=None, *, jump=None)`**

   Compute the stack effect of *opcode* with argument *oparg*.

   If the code has a jump target and *jump* is `True`, `stack_effect`
   will return the stack effect of jumping.  If *jump* is `False`,
   it will return the stack effect of not jumping. And if *jump* is
   `None` (default), it will return the maximal stack effect of both cases.

   New in version 3.4

   Changed in version 3.8
      Added *jump* parameter.

   Changed in version 3.13
      If `oparg` is omitted (or `None`), the stack effect is now returned
      for `oparg=0`. Previously this was an error for opcodes that use their
      arg. It is also no longer an error to pass an integer `oparg` when
      the `opcode` does not use it; the `oparg` in this case is ignored.

---
Source: Python documentation, https://docs.python.org/3/library/dis.html. Licence: PSF License 2, examples 0BSD.
