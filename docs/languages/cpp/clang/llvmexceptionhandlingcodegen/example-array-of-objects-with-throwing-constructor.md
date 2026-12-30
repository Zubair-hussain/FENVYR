# LLVM IR Generation for EH and Cleanups: Example: Array of Objects with Throwing Constructor

Consider:

```c++
class MyClass {
public:
  MyClass(); // may throw
  ~MyClass();
};
void doSomething(); // may throw
void f() {
  MyClass arr[4];
  doSomething();
}
```

### High-level behavior

- Construction of `arr` proceeds element-by-element. If an element constructor
  throws, destructors must run for any elements that were successfully
  constructed before the throw in reverse order of construction.
- After full construction, the call to `doSomething` may throw, in which case
  the destructors for all constructed elements must run, in reverse order.
- On normal exit, destructors for all elements run in reverse order.

### Codegen flow and key components

- The surrounding compound statement enters a `CodeGenFunction::LexicalScope`,
  which is a `RunCleanupsScope` and is responsible for popping local cleanups
  at the end of the block.
- `CodeGenFunction::EmitDecl` routes the local variable to
  `CodeGenFunction::EmitVarDecl` and then `CodeGenFunction::EmitAutoVarDecl`,
  which in turn calls `EmitAutoVarAlloca`, `EmitAutoVarInit`, and
  `EmitAutoVarCleanups`.
- `CodeGenFunction::EmitCXXAggrConstructorCall` emits the array constructor
  loop. While emitting the loop body, it enters a `RunCleanupsScope` and uses
  `CodeGenFunction::pushRegularPartialArrayCleanup` to register a
  cleanup before calling `CodeGenFunction::EmitCXXConstructorCall` for one
  element in the loop iteration. If this constructor were to throw an exception,
  the cleanup handler would destroy the previously constructed elements in
  reverse order.
- `CodeGenFunction::EmitAutoVarCleanups` calls `emitAutoVarTypeCleanup`,
  which ultimately registers a `DestroyObject` cleanup via
  `CodeGenFunction::pushDestroy` / `pushFullExprCleanup` for the full-array
  destructor path.
- `DestroyObject` uses `CodeGenFunction::destroyCXXObject`, which emits the
  actual destructor call via `CodeGenFunction::EmitCXXDestructorCall`.
- Cleanup emission helpers (e.g., `CodeGenFunction::PopCleanupBlock` and
  `CodeGenFunction::EmitBranchThroughCleanup`) thread both normal and EH exits
  through the cleanup blocks as scopes are popped.
- The cleanup is represented as an `EHCleanupScope` on `EHScopeStack`, and
  its `Emit` method generates a loop that calls the destructor on the
  initialized range in reverse order.

The above function names and flow are accurate as of LLVM 22.0, but this is
subject to change as the code evolves, and this document might not be updated to
reflect the exact functions used.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LLVMExceptionHandlingCodeGen.html. Licence: Apache-2.0 with LLVM exceptions.
