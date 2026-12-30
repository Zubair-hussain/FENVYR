# Constant Interpreter: Bytecode Execution

Bytecode is executed using a stack-based interpreter. The execution
context consists of an `InterpStack`, along with a chain of
`InterpFrame` objects storing the call frames. Frames are built by
call instructions and destroyed by return instructions. They perform
one allocation to reserve space for all locals in a single block.
These objects store all the required information to emit stack traces
whenever evaluation fails.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ConstantInterpreter.html. Licence: Apache-2.0 with LLVM exceptions.
