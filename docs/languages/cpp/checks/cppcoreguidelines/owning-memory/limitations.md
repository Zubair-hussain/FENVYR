# cppcoreguidelines-owning-memory: Limitations

Using `gsl::owner<T*>` in a typedef or alias is not handled correctly.

```c++
using heap_int = gsl::owner<int*>;
heap_int allocated = new int(42); // False positive!
```

The `gsl::owner<T*>` is declared as a templated type alias.
In template functions and classes, like in the example below, the information
of the type aliases gets lost. Therefore using `gsl::owner<T*>` in a heavy templated
code base might lead to false positives.

Known code constructs that do not get diagnosed correctly are:

- `std::exchange`
- `std::vector<gsl::owner<T*>>`

```c++
// This template function works as expected. Type information doesn't get lost.
template <typename T>
void delete_owner(gsl::owner<T*> owned_object) {
  delete owned_object; // Everything alright
}

gsl::owner<int*> function_that_returns_owner() { return gsl::owner<int*>(new int(42)); }

// Type deduction does not work for auto variables.
// This is caught by the check and will be noted accordingly.
auto OwnedObject = function_that_returns_owner(); // Type of OwnedObject will be int*

// Problematic function template that looses the typeinformation on owner
template <typename T>
void bad_template_function(T some_object) {
  // This line will trigger the warning, that a non-owner is assigned to an owner
  gsl::owner<T*> new_owner = some_object;
}

// Calling the function with an owner still yields a false positive.
bad_template_function(gsl::owner<int*>(new int(42)));

// The same issue occurs with templated classes like the following.
template <typename T>
class OwnedValue {
public:
  const T getValue() const { return _val; }
private:
  T _val;
};

// Code, that yields a false positive.
OwnedValue<gsl::owner<int*>> Owner(new int(42)); // Type deduction yield T -> int *
// False positive, getValue returns int* and not gsl::owner<int*>
gsl::owner<int*> OwnedInt = Owner.getValue();
```

Another limitation of the current implementation is only the type based
checking. Suppose you have code like the following:

```c++
// Two owners with assigned resources
gsl::owner<int*> Owner1 = new int(42);
gsl::owner<int*> Owner2 = new int(42);

Owner2 = Owner1; // Conceptual Leak of initial resource of Owner2!
Owner1 = nullptr;
```

The semantic of a `gsl::owner<T*>` is mostly like a `std::unique_ptr<T>`,
therefore assignment of two `gsl::owner<T*>` is considered a move, which
requires that the resource `Owner2` must have been released before the
assignment. This kind of condition could be caught in later improvements of
this check with flowsensitive analysis. Currently, the
[Clang Static Analyzer](https://clang.llvm.org/docs/ClangStaticAnalyzer.html)
catches this bug for dynamic memory, but not for general types of resources.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/cppcoreguidelines/owning-memory.html. Licence: Apache-2.0 with LLVM exceptions.
