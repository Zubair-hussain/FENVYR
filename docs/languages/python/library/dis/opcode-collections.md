# dis --- Disassembler for Python bytecode: Opcode collections

These collections are provided for automatic introspection of bytecode
instructions:

Changed in version 3.12
   The collections now contain pseudo instructions and instrumented
   instructions as well. These are opcodes with values `>= MIN_PSEUDO_OPCODE`
   and `>= MIN_INSTRUMENTED_OPCODE`.

**`opname`**

   Sequence of operation names, indexable using the bytecode.

**`opmap`**

   Dictionary mapping operation names to bytecodes.

**`cmp_op`**

   Sequence of all compare operation names.

**`hasarg`**

   Sequence of bytecodes that use their argument.

   New in version 3.12

**`hasconst`**

   Sequence of bytecodes that access a constant.

**`hasfree`**

   Sequence of bytecodes that access a `free (closure) variable`.
   'free' in this context refers to names in the current scope that are
   referenced by inner scopes or names in outer scopes that are referenced
   from this scope.  It does *not* include references to global or builtin scopes.

**`hasname`**

   Sequence of bytecodes that access an attribute by name.

**`hasjump`**

   Sequence of bytecodes that have a jump target. All jumps
   are relative.

   New in version 3.13

**`haslocal`**

   Sequence of bytecodes that access a local variable.

**`hascompare`**

   Sequence of bytecodes of Boolean operations.

**`hasexc`**

   Sequence of bytecodes that set an exception handler.

   New in version 3.12

**`hasjrel`**

   Sequence of bytecodes that have a relative jump target.

   Deprecated since version 3.13
      All jumps are now relative. Use `hasjump`.

**`hasjabs`**

   Sequence of bytecodes that have an absolute jump target.

   Deprecated since version 3.13
      All jumps are now relative. This list is empty.

---
Source: Python documentation, https://docs.python.org/3/library/dis.html. Licence: PSF License 2, examples 0BSD.
