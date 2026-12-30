# Constant Interpreter: Bytecode Compilation

Bytecode compilation is handled in `Compiler.h` for statements
and for expressions. The compiler has two different
backends: one to generate bytecode for functions (`ByteCodeEmitter`) and
one to directly evaluate expressions as they are compiled, without
generating bytecode (`EvalEmitter`). All functions are compiled to
bytecode, while toplevel expressions used in constant contexts are directly
evaluated since the bytecode would never be reused. This mechanism aims to
pave the way towards replacing the evaluator, improving its performance on
functions and loops, while being just as fast on single-use toplevel
expressions.

The interpreter relies on stack-based, strongly-typed opcodes. The glue
logic between the code generator, along with the enumeration and
description of opcodes, can be found in `Opcodes.td`. The opcodes are
implemented as generic template methods in `Interp.h` and instantiated
with the relevant primitive types by the interpreter loop or by the
evaluating emitter.

### Primitive Types

- `PT_{U|S}int{8|16|32|64}`

  Signed or unsigned integers of a specific bit width.
  1-byte types are also 1 byte in size. Sizes >= 16 bits are implemented
  using the `Integral` class. They take up 24 bytes each since they
  need to be able to represent a pointer that has been casted to an integer.

- `PT_IntAP`

  Signed or unsigned integers of an arbitrary, but fixed width used to
  implement integral types which are required by the target, but are not
  supported by the host. Under the hood, they rely on `APInt`. The
  `Integral` specialisation for these types is required by opcodes to
  share an implementation with fixed integrals.

- `PT_Bool`

  Representation for boolean types, essentially a 1-bit unsigned
  `Integral`.

- `PT_Float`

  Arbitrary, but fixed precision floating point numbers. Could be
  specialised in the future similarly to integers in order to improve
  floating point performance.

- `PT_Ptr`

  Pointer type, defined in `"Pointer.h"`. The most common type of
  pointer is a "BlockPointer", which points to an `interp::Block`.
  But other pointer types exist, such as typeid pointers or
  integral pointers.

- `PT_MemberPtr`

  Member pointer type, can also be a null member pointer. Defined
  in `"MemberPointer.h"`

### Composite types

The interpreter distinguishes two kinds of composite types: arrays and
records (structs and classes). Unions are represented as records, except
at most a single field can be marked as active. The contents of inactive
fields are kept until they are reactivated and overwritten.
Complex numbers (`_Complex`) and vectors
(`__attribute((vector_size(16)))`) are treated as arrays.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ConstantInterpreter.html. Licence: Apache-2.0 with LLVM exceptions.
