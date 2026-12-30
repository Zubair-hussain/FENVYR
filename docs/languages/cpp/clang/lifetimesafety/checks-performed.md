# Lifetime Safety Analysis: Checks Performed

### Use after scope

This check warns when a pointer or reference is used after the stack variable
it refers to has gone out of scope.

### Use after free

This check warns when a pointer or reference is used after the object it refers
to has been freed.

### Return of stack address

This check warns when a function returns a pointer or reference to a
stack-allocated variable, which will be destroyed when the function returns,
leaving the caller with a dangling pointer.

### Dangling field

This check warns when a constructor or method assigns a pointer to a
stack-allocated variable or temporary to a field of the class.

### Use after invalidation (experimental)

This check warns when a pointer, reference or view is used after an operation
that may have invalidated it. This includes references to container elements
used after a container operation, and pointers to objects managed by owners such
as `std::unique_ptr` after operations like `reset`. For example, adding
elements to `std::vector` may cause reallocation, invalidating all existing
iterators, pointers and references to its elements.

**Note:** Invalidation checking is highly experimental and may produce false positives.
It is not enabled by `-Wlifetime-safety`; use
`-Wlifetime-safety-experimental-invalidation` or `-Wlifetime-safety-experimental`.

The analysis also treats explicit destruction as invalidation. Explicit
destructor calls and `std::destroy_at` invalidate pointers, references and
views into the destroyed object.

```c++
#include <memory>
#include <string>

void explicit_destruction() {
  std::string s = "hello";
  const char *p = s.data(); // warning: object whose reference is captured is later invalidated
  std::destroy_at(&s);      // note: invalidated here
  (void)*p;                 // note: later used here
}

void unique_ptr_reset() {
  std::unique_ptr<int> u(new int(0));
  int *p = u.get(); // warning: object whose reference is captured is later invalidated
  u.reset();        // note: invalidated here
  (void)*p;         // note: later used here
}
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LifetimeSafety.html. Licence: Apache-2.0 with LLVM exceptions.
