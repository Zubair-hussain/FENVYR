# LLVM IR Generation for EH and Cleanups: Example: Temporary object materialization

Consider:

```c++
class MyClass {
public:
  MyClass();
  ~MyClass();
};
void useMyClass(MyClass &);
void f() {
  useMyClass(MyClass());
}
```

### High-level behavior

- The temporary `MyClass` is materialized for the call argument.
- The temporary must be destroyed at the end of the full-expression, both on
  the normal path and on the exceptional path if `useMyClass` throws.
- If the constructor throws, the temporary is not considered constructed and no
  destructor runs.

### Codegen flow and key functions

- `CodeGenFunction::EmitExprWithCleanups` wraps the full-expression in a
  `RunCleanupsScope` so that full-expression cleanups are run after the call.
- `CodeGenFunction::EmitMaterializeTemporaryExpr` creates storage for the
  temporary via `createReferenceTemporary` and initializes it. For record
  temporaries this flows through `EmitAnyExprToMem` and
  `CodeGenFunction::EmitCXXConstructExpr`, which calls
  `CodeGenFunction::EmitCXXConstructorCall`.
- `pushTemporaryCleanup` registers the destructor as a full-expression
  cleanup by calling `CodeGenFunction::pushDestroy` for
  `SD_FullExpression` temporaries.
- The cleanup ultimately uses `DestroyObject` and
  `CodeGenFunction::destroyCXXObject`, which emits
  `CodeGenFunction::EmitCXXDestructorCall`.

The above function names and flow are accurate as of LLVM 22.0, but this is
subject to change as the code evolves, and this document might not be updated to
reflect the exact functions used.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LLVMExceptionHandlingCodeGen.html. Licence: Apache-2.0 with LLVM exceptions.
