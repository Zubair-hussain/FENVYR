# test --- Regression tests package for Python: test.support.bytecode_helper --- Support tools for testing correct bytecode generation

**`test.support.bytecode_helper`**

The `test.support.bytecode_helper` module provides support for testing
and inspecting bytecode generation.

New in version 3.9

The module defines the following class:

**`BytecodeTestCase(unittest.TestCase)`**

   This class has custom assertion methods for inspecting bytecode.

**`BytecodeTestCase.get_disassembly_as_string(co)`**

   Return the disassembly of *co* as string.

**`BytecodeTestCase.assertInBytecode(x, opname, argval=_UNSPECIFIED)`**

   Return instr if *opname* is found, otherwise throws `AssertionError`.

**`BytecodeTestCase.assertNotInBytecode(x, opname, argval=_UNSPECIFIED)`**

   Throws `AssertionError` if *opname* is found.

---
Source: Python documentation, https://docs.python.org/3/library/test.html. Licence: PSF License 2, examples 0BSD.
