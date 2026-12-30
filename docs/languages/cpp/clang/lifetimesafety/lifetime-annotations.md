# Lifetime Safety Analysis: Lifetime Annotations

While lifetime analysis can detect many issues without annotations, its
precision increases significantly when types and functions are annotated with
lifetime contracts. These annotations clarify ownership semantics and lifetime
dependencies, enabling the analysis to reason more accurately about pointer
validity across function calls.

### Owner and Pointer Types

Lifetime analysis distinguishes between types that own the data they point to
(Owners) and types that are non-owning views or references to data owned by
others (Pointers). This distinction is made using GSL-style attributes:

- `[[gsl::Owner]]`: For types that manage the lifetime of a resource,
  like `std::string`, `std::vector`, `std::unique_ptr`.
- `[[gsl::Pointer]]`: For non-owning types that borrow resources,
  like `std::string_view`, or raw pointers (which are
  implicitly treated as pointers).

Many common STL types, such as `std::string_view` and container iterators,
are automatically recognized as Pointers or Owners. You can annotate your own
types using these attributes:

```c++
#include <string>
#include <string_view>

// Owner type
struct [[gsl::Owner]] MyObj {
  std::string Data = "Hello";
};

// View type
struct [[gsl::Pointer]] View {
  std::string_view SV;
  View() = default;
  View(const MyObj& O) : SV(O.Data) {}
  void use() const {}
};

void test() {
  View v;
  {
    MyObj o;
    v = o; // warning: object whose reference is captured does not live long enough
  }        // note: destroyed here
  v.use(); // note: later used here
}
```

Without these annotations, the analysis may not be able to determine whether a
type is owning or borrowing, which can affect analysis precision. For more
details on these attributes, see the Clang attribute reference for
[gsl::Owner](AttributeReference.md#owner) and
[gsl::Pointer](AttributeReference.md#pointer).

**Note:** Types with mixed ownership semantics (owning some data while holding views to
other data) or types with multiple view fields with different lifetimes should
not be annotated. The analysis does not yet support expressing such nuanced
lifetime relationships.
Future enhancements, such as named lifetimes, may provide better support for
these patterns.

### LifetimeBound

The `[[clang::lifetimebound]]` attribute can be applied to function parameters
or to the implicit `this` parameter of a method (by placing it after the
method declarator). It indicates that the returned value becomes invalid when
the attributed parameter or `this` object is destroyed.
This is crucial for functions that return views or references to their
arguments.

```c++
#include <string>
#include <string_view>

struct MyOwner {
  std::string s;
  std::string_view getView() const [[clang::lifetimebound]] { return s; }
};

void test_lifetimebound() {
  std::string_view sv;
  sv = MyOwner().getView(); // getView() is called on a temporary MyOwner
                           // warning: object whose reference is captured does not live long enough
                           // note: destroyed here
  (void)sv;                // note: later used here
}
```

Without `[[clang::lifetimebound]]` on `getView()`, the analysis would not
know that the value returned by `getView()` depends on the temporary
`MyOwner` object, and it would not be able to diagnose the dangling `sv`.

The analysis also tracks record types returned from functions and constructors
with `[[clang::lifetimebound]]` annotated parameters:

```c++
#include <string>

struct StringView {
  StringView();
  StringView(const std::string &s [[clang::lifetimebound]]);
};

StringView getStringView(const std::string &s [[clang::lifetimebound]]);

void test() {
  StringView a, b;
  {
    std::string s = "temp";
    StringView tmp(s);    // warning: object whose reference is captured does not live long enough
    a = tmp;
    b = getStringView(s); // warning: object whose reference is captured does not live long enough
  }                       // note: destroyed here
  (void)a;                // note: later used here
  (void)b;                // note: later used here
}
```

For more details, see [lifetimebound](AttributeReference.md#lifetimebound).

### NoEscape

The `[[clang::noescape]]` attribute can be applied to function parameters of
pointer or reference type. It indicates that the function will not allow the
parameter to escape its scope, for example, by returning it or assigning it to
a field or global variable. This is useful for parameters passed to callbacks
or visitors that are only used during the call and not stored.

For more details, see [noescape](AttributeReference.md#noescape).

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LifetimeSafety.html. Licence: Apache-2.0 with LLVM exceptions.
