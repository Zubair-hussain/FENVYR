# cppcoreguidelines-owning-memory

Implements the type-based semantics of `gsl::owner<T*>`, which
allows static analysis on code, that uses raw pointers to handle resources
like dynamic memory, but won't introduce RAII concepts.

This check implements [I.11](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#i11-never-transfer-ownership-by-a-raw-pointer-t-or-reference-t),
[C.33](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#c33-if-a-class-has-an-owning-pointer-member-define-a-destructor),
[R.3](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#r3-a-raw-pointer-a-t-is-non-owning)
and [GSL.Views](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#ss-views)
from the C++ Core Guidelines.
The definition of a `gsl::owner<T*>` is straight forward

```c++
namespace gsl { template <typename T> owner = T; }
```

It is therefore simple to introduce the owner even without using an implementation of
the [Guideline Support Library](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#s-gsl).

All checks are purely type based and not (yet) flow sensitive.

The following examples will demonstrate the correct and incorrect
initializations of owners, assignment is handled the same way.
Note that both `new` and `malloc()`-like resource functions are
considered to produce resources.

```c++
// Creating an owner with factory functions is checked.
gsl::owner<int*> function_that_returns_owner() { return gsl::owner<int*>(new int(42)); }

// Dynamic memory must be assigned to an owner
int* Something = new int(42); // BAD, will be caught
gsl::owner<int*> Owner = new int(42); // Good
gsl::owner<int*> Owner = new int[42]; // Good as well

// Returned owner must be assigned to an owner
int* Something = function_that_returns_owner(); // Bad, factory function
gsl::owner<int*> Owner = function_that_returns_owner(); // Good, result lands in owner

// Something not a resource or owner should not be assigned to owners
int Stack = 42;
gsl::owner<int*> Owned = &Stack; // Bad, not a resource assigned
```

In the case of dynamic memory as resource, only `gsl::owner<T*>` variables are allowed
to be deleted.

```c++
// Example Bad, non-owner as resource handle, will be caught.
int* NonOwner = new int(42); // First warning here, since new must land in an owner
delete NonOwner; // Second warning here, since only owners are allowed to be deleted

// Example Good, Ownership correctly stated
gsl::owner<int*> Owner = new int(42); // Good
delete Owner; // Good as well, statically enforced, that only owners get deleted
```

The check will furthermore ensure, that functions, that expect a
`gsl::owner<T*>` as argument get called with either a `gsl::owner<T*>` or
a newly created resource.

```c++
void expects_owner(gsl::owner<int*> o) { delete o; }

// Bad Code
int NonOwner = 42;
expects_owner(&NonOwner); // Bad, will get caught

// Good Code
gsl::owner<int*> Owner = new int(42);
expects_owner(Owner); // Good
expects_owner(new int(42)); // Good as well, recognized created resource

// Port legacy code for better resource-safety
gsl::owner<FILE*> File = fopen("my_file.txt", "rw+");
FILE* BadFile = fopen("another_file.txt", "w"); // Bad, warned

// ... use the file

fclose(File); // Ok, File is annotated as 'owner<>'
fclose(BadFile); // BadFile is not an 'owner<>', will be warned
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/cppcoreguidelines/owning-memory.html. Licence: Apache-2.0 with LLVM exceptions.
