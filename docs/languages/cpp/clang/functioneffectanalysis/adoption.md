# Function Effect Analysis: Adoption

There are a few common issues that arise when adopting the `nonblocking` and `nonallocating`
attributes.

### C++ exceptions

Exceptions pose a challenge to the adoption of the performance constraints. Common library functions
which throw exceptions include:

| Method                         | Alternative                                                       |
| ------------------------------ | ----------------------------------------------------------------- |
| `std::vector<T>::at()`         | `operator[](size_t)`, after verifying that the index is in range. |
| `std::optional<T>::value()`    | `operator*`, after checking `has_value()` or `operator bool()`.   |
| `std::expected<T, E>::value()` | Same as for `std::optional<T>::value()`.                          |

### `std::function<R(Args...)>`

`std::function<R(Args...)>` is generally incompatible with `nonblocking` and `nonallocating`
code, because a typical implementation may allocate heap memory in the constructor.

Alternatives:

- `std::function_ref` (available in C++26 or as `llvm::function_ref`). This is appropriate and
  optimal when a functor's lifetime does not need to extend past the function that created it.
- `inplace_function` from WG14. This solves the allocation problem by giving the functor wrapper
  a fixed size known at compile time and using an inline buffer.

While these alternatives both address the heap allocation of `std::function`, they are still
obstacles to `nonblocking/nonallocating` verification, for reasons detailed in the next section.

### Interactions with type-erasure techniques

`std::function<R(Args...)>` illustrates a common C++ type-erasure technique. Using template
argument deduction, it decomposes a function type into its return and parameter types. Additional
components of the function type, including `noexcept`, `nonblocking`, `nonallocating`, and any
other attributes, are discarded.

Standard library support for these components of a function type is not immediately forthcoming.

Code can work around this limitation in either of two ways:

1. Avoid abstractions like `std::function` and instead work directly with the original lambda type.
2. Create a specialized alternative, e.g. `nonblocking_function_ref<R(Args...)>` where all function
   pointers used in the implementation and its interface are `nonblocking`.

As an example of the first approach, when using a lambda as a *Callable* template parameter, the
attribute is preserved:

```c++
std::sort(vec.begin(), vec.end(),
  [](const Elem& a, const Elem& b) [[clang::nonblocking]] { return a.mem < b.mem; });
```

Here, the type of the `Compare` template parameter is an anonymous class generated from the
lambda, with an `operator()` method holding the `nonblocking` attribute.

A complication arises when a *Callable* template parameter, instead of being a lambda or class
implementing `operator()`, is a function pointer:

```c++
static bool compare_elems(const Elem& a, const Elem& b) [[clang::nonblocking]] {
  return a.mem < b.mem; };

std::sort(vec.begin(), vec.end(), compare_elems);
```

Here, the type of `compare_elems` is decomposed to `bool(const Elem&, const Elem&)`, without
`nonblocking`, when forming the template parameter. This can be solved using the second approach,
creating a specialized alternative which explicitly requires the attribute. In this case, it's
possible to use a small wrapper to transform the function pointer into a functor:

```c++
template <typename>
class nonblocking_fp;

template <typename R, typename... Args>
class nonblocking_fp<R(Args...)> {
public:
  using impl_t = R (*)(Args...) [[clang::nonblocking]];

private:
  impl_t mImpl{ nullptr_t };
public:
  nonblocking_fp() = default;
  nonblocking_fp(impl_t f) : mImpl{ f } {}

  R operator()(Args... args) const
  {
    return mImpl(std::forward<Args>(args)...);
  }
};

// deduction guide (like std::function's)
template< class R, class... ArgTypes >
nonblocking_fp( R(*)(ArgTypes...) ) -> nonblocking_fp<R(ArgTypes...)>;

// --

// Wrap the function pointer in a functor which preserves nonblocking.
std::sort(vec.begin(), vec.end(), nonblocking_fp{ compare_elems });
```

Now, the `nonblocking` attribute of `compare_elems` is verified when it is converted to a
`nonblocking` function pointer, as the argument to `nonblocking_fp`'s constructor. The template
parameter is the functor class `nonblocking_fp`.

### Static local variables

Static local variables are often used for lazily-constructed globals (Meyers singletons). Beyond the
compiler's use of a lock to ensure thread-safe initialization, it is dangerously easy to
inadvertently trigger initialization, involving heap allocation, from a `nonblocking` or
`nonallocating` context.

Generally, such singletons need to be replaced by globals, and care must be taken to ensure their
initialization before they are used from `nonblocking` or `nonallocating` contexts.

### Annotating libraries

It can be surprising that the analysis does not depend on knowledge of any primitives; it simply
assumes the worst, that all function calls are unsafe unless explicitly marked as safe or able to be
inferred as safe. With `nonblocking`, this appears to suffice for all but the most primitive of
spinlocks.

At least for an operating system's C functions, it is possible to define an override header which
redeclares safe common functions (e.g. `pthread_self()`) with the addition of `nonblocking`.
This may help in adopting the feature incrementally.

It also helps that many of the functions in the standard C libraries (notably `<math.h>`)
are treated as built-in functions by Clang, which the diagnosis understands to be safe.

Much of the C++ standard library consists of inline templated functions which work well with
inference. A small number of primitives may need explicit `nonblocking/nonallocating` attributes.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/FunctionEffectAnalysis.html. Licence: Apache-2.0 with LLVM exceptions.
