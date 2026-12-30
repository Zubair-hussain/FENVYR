# C++ Safe Buffers: Backwards Compatibility, Interoperation with Unsafe Code, Customization

Some of the code changes described above can be somewhat intrusive.
For example, changing a function that previously accepted a pointer and a size
separately, to accept a `std::span` instead, may require you to update
every call site of the function. This is often undesirable and sometimes
completely unacceptable when backwards compatibility is required.

In order to facilitate **incremental adoption** of the coding convention
described above, as well as to handle various unusual situations, the compiler
provides two additional facilities to give the user more control over
`-Wunsafe-buffer-usage` diagnostics:

- `#pragma clang unsafe_buffer_usage` to mark code as unsafe and **suppress**
  `-Wunsafe-buffer-usage` warnings in that code.
- `[[clang::unsafe_buffer_usage]]` to annotate potential sources of
  discontinuity of bounds information -- thus introducing
  **additional** `-Wunsafe-buffer-usage` warnings.

In this section we describe these facilities in detail and show how they can
help you with various unusual situations.

### Suppress unwanted warnings with `#pragma clang unsafe_buffer_usage`

If you really need to write unsafe code, you can always suppress all
`-Wunsafe-buffer-usage` warnings in a section of code by surrounding
that code with the `unsafe_buffer_usage` pragma. For example, if you don't
want to address the warning in our example function `get_last_element()`,
here is how you can suppress it:

```
int get_last_element(int *pointer, size_t size) {
  #pragma clang unsafe_buffer_usage begin
  return ptr[size - 1]; // warning suppressed
  #pragma clang unsafe_buffer_usage end
}
```

This behavior is analogous to `#pragma clang diagnostic` ([documentation](UsersManual.md#controlling-diagnostics-via-pragmas))
However, `#pragma clang unsafe_buffer_usage` is specialized and recommended
over `#pragma clang diagnostic` for a number of technical and non-technical
reasons. Most importantly, `#pragma clang unsafe_buffer_usage` is more
suitable for security audits because it is significantly simpler and
describes unsafe code in a more formal manner. On the contrary,
`#pragma clang diagnostic` comes with a push/pop syntax (as opposed to
the begin/end syntax) and it offers ways to suppress warnings without
mentioning them by name (such as `-Weverything`), which can make it
difficult to determine at a glance whether the warning is suppressed
on any given line of code.

There are a few natural reasons to use this pragma:

- In implementations of safe custom containers. You need this because ultimately
  `-Wunsafe-buffer-usage` cannot help you verify that your custom container
  is safe. It will naturally remind you to audit your container's implementation
  to make sure it has all the necessary runtime checks, but ultimately you'll
  need to suppress it once the audit is complete.
- In performance-critical code where bounds-safety-related runtime checks
  cause an unacceptable performance regression. The compiler can theoretically
  optimize them away (eg. replace a repeated bounds check in a loop with
  a single check before the loop) but it is not guaranteed to do that.
- For incremental adoption purposes. If you want to adopt the coding convention
  gradually, you can always surround an entire file with the
  `unsafe_buffer_usage` pragma and then "make holes" in it whenever
  you address warnings on specific portions of the code.
- In the code that interoperates with unsafe code. This may be code that
  will never follow the programming model (such as plain C code that will
  never be converted to C++) or with the code that simply haven't been converted
  yet.

- In `main(int argc, char **argv)`, where the function signature is fixed by the
  language standard and `argv` cannot be changed to a `std::span`. Warnings on
  `main`'s `argv` parameter can also be selectively suppressed via the
  `-Wno-unsafe-buffer-usage-main-argv` compiler flag.

Interoperation with unsafe code may require a lot of suppressions.
You are encouraged to introduce "unsafe wrapper functions" for various unsafe
operations that you need to perform regularly.

For example, if you regularly receive pointer/size pairs from unsafe code,
you may want to introduce a wrapper function for the unsafe span constructor:

```
#pragma clang unsafe_buffer_usage begin

template <typename T>
std::span<T> unsafe_forge_span(T *pointer, size_t size) {
  return std::span(pointer, size);
}

#pragma clang unsafe_buffer_usage end
```

Such wrapper function can be used to suppress warnings about unsafe span
constructor usage in a more ergonomic manner:

```
void use_unsafe_c_struct(unsafe_c_struct *s) {
  // No warning here.
  std::span<int> sp = unsafe_forge_span(s->pointer, s->size);
  // ...
}
```

The code remains unsafe but it also continues to be nicely readable, and it
proves that `-Wunsafe-buffer-usage` has done it best to notify you about
the potential unsafety. A security auditor will need to keep an eye on such
unsafe wrappers. **It is still up to you to confirm that the bounds information
passed into the wrapper is correct.**

### Flag bounds information discontinuities with `[[clang::unsafe_buffer_usage]]`

The clang attribute `[[clang::unsafe_buffer_usage]]`
([attribute documentation](AttributeReference.md#unsafe-buffer-usage))
allows the user to annotate various objects, such as functions or member
variables, as incompatible with the Safe Buffers programming model.
You are encouraged to do that for arbitrary reasons, but typically the main
reason to do that is when an unsafe function needs to be provided for
backwards compatibility.

For example, in the previous section we've seen how the example function
`get_last_element()` needed to have its parameter types changed in order
to preserve the continuity of bounds information when receiving a buffer pointer
from the caller. However, such a change breaks both API and ABI compatibility.
The code that previously used this function will no longer compile, nor link,
until every call site of that function is updated. You can reclaim the
backwards compatibility -- in terms of both API and ABI -- by adding
a "compatibility overload":

```
int get_last_element(std::span<int> sp) {
  return sp[sp.size() - 1];
}

[[clang::unsafe_buffer_usage]] // Please use the new function.
int get_last_element(int *pointer, size_t size) {
  // Avoid code duplication - simply invoke the safe function!
  // The pragma suppresses the unsafe constructor warning.
  #pragma clang unsafe_buffer_usage begin
  return get_last_element(std::span(pointer, size));
  #pragma clang unsafe_buffer_usage end
}
```

Such an overload allows the surrounding code to continue to work.
It is both source-compatible and binary-compatible. It is also strictly safer
than the original function because the unsafe buffer access through raw pointer
is replaced with a safe `std::span` access no matter how it's called. However,
because it requires the caller to pass the pointer and the size separately,
it violates our "bounds information continuity" principle. This means that
the callers who care about bounds safety needs to be encouraged to use the
`std::span`-based overload instead. Luckily, the attribute
`[[clang::unsafe_buffer_usage]]` causes a `-Wunsafe-buffer-usage` warning
to be displayed at every call site of the compatibility overload in order to
remind the callers to update their code:

```
void use_last_element() {
  std::vector<int> vec { 1, 2, 3 };

  // no warning
  int x = get_last_element(vec);

  // warning: this overload introduces unsafe buffer manipulation
  int x = get_last_element(vec.data(), vec.size());
}
```

The compatibility overload can be further simplified with the help of the
`unsafe_forge_span()` wrapper as described in the previous section --
and it even makes the pragmas unnecessary:

```
[[clang::unsafe_buffer_usage]] // Please use the new function.
int get_last_element(int *pointer, size_t size) {
  // Avoid code duplication - simply invoke the safe function!
  return get_last_element(unsafe_forge_span(pointer, size));
}
```

Notice how the attribute `[[clang::unsafe_buffer_usage]]` does **not**
suppress the warnings within the function on its own. Similarly, functions whose
entire definitions are covered by `#pragma clang unsafe_buffer_usage` do
**not** become automatically annotated with the attribute
`[[clang::unsafe_buffer_usage]]`. They serve two different purposes:

- The pragma says that the function isn't safely **written**;
- The attribute says that the function isn't safe to **use**.

Also notice how we've made an **unsafe** wrapper for a **safe** function.
This is significantly better than making a **safe** wrapper for an **unsafe**
function. In other words, the following solution is significantly more unsafe
and undesirable than the previous solution:

```
int get_last_element(std::span<int> sp) {
  // You've just added that attribute, and now you need to
  // immediately suppress the warning that comes with it?
  #pragma clang unsafe_buffer_usage begin
  return get_last_element(sp.data(), sp.size());
  #pragma clang unsafe_buffer_usage end
}

[[clang::unsafe_buffer_usage]]
int get_last_element(int *pointer, size_t size) {
  // This access is still completely unchecked. What's the point of having
  // perfect bounds information if you aren't performing runtime checks?
  #pragma clang unsafe_buffer_usage begin
  return ptr[size - 1];
  #pragma clang unsafe_buffer_usage end
}
```

**Structs and classes**, unlike functions, cannot be overloaded. If a struct
contains an unsafe buffer (in the form of a nested array or a pointer/size pair)
then it is typically impossible to replace them with a safe container (such as
`std::array` or `std::span` respectively) without breaking the layout
of the struct and introducing both source and binary incompatibilities with
the surrounding client code.

Additionally, member variables of a class cannot be naturally "hidden" from
client code. If a class needs to be used by clients who haven't updated to
C++20 yet, you cannot use the C++20-specific `std::span` as a member variable
type. If the definition of a struct is shared with plain C code that manipulates
member variables directly, you cannot use any C++-specific types for these
member variables.

In such cases there's usually no backwards-compatible way to use safe types
directly. The best option is usually to discourage the clients from using
member variables directly by annotating the member variables with the attribute
`[[clang::unsafe_buffer_usage]]`, and then to change the interface
of the class to provide safe "accessors" to the unsafe data.

For example, let's assume the worst-case scenario: `struct foo` is an unsafe
struct type fully defined in a header shared between plain C code and C++ code:

```
struct foo {
  int *pointer;
  size_t size;
};
```

In this case you can achieve safety in C++ code by annotating the member
variables as unsafe and encapsulating them into safe accessor methods:

```
struct foo {
  [[clang::unsafe_buffer_usage]]
  int *pointer;
  [[clang::unsafe_buffer_usage]]
  size_t size;

// Avoid showing this code to clients who are unable to digest it.
#if __cplusplus >= 202002L
  std::span<int> get_pointer_as_span() {
    #pragma clang unsafe_buffer_usage begin
    return std::span(pointer, size);
    #pragma clang unsafe_buffer_usage end
  }

  void set_pointer_from_span(std::span<int> sp) {
    #pragma clang unsafe_buffer_usage begin
    pointer = sp.data();
    size = sp.size();
    #pragma clang unsafe_buffer_usage end
  }

  // Potentially more utility functions.
#endif
};
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SafeBuffers.html. Licence: Apache-2.0 with LLVM exceptions.
