# llvm-prefer-register-over-unsigned

Finds historical use of `unsigned` to hold vregs and physregs and rewrites
them to use `Register`.

Currently this works by finding all variables of unsigned integer type whose
initializer begins with an implicit cast from `Register` to `unsigned`.

```cpp
void example(MachineOperand &MO) {
  unsigned Reg = MO.getReg();
  ...
}
```

becomes:

```cpp
void example(MachineOperand &MO) {
  Register Reg = MO.getReg();
  ...
}
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/llvm/prefer-register-over-unsigned.html. Licence: Apache-2.0 with LLVM exceptions.
