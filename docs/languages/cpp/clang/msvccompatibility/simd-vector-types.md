# MSVC compatibility: SIMD vector types

Clang's simd vector types are builtin types and not user defined types as in MSVC. This does have some observable behavior changes.
We will look at the x86 `__m128` type for the examples below but the statements apply to all vector types including ARM's `float32x4_t`.

There are no members that can be accessed on the vector types. Vector types are not structs in clang.
You cannot use `__m128.m128_f32[0]` to access the first element of the `__m128`.
This also means struct initialization like `__m128{ { 0.0f, 0.0f, 0.0f, 0.0f } }` will not compile with clang.

Since vector types are builtin types, clang implements operators on them natively.

```c++
#ifdef _MSC_VER
__m128 operator+(__m128 a, __m128 b) { return _mm_add_ps(a, b); }
#endif
```

The above code will fail to compile since overloaded 'operator+' must have at least one parameter of class or enumeration type.
You will need to fix such code to have the check `#if defined(_MSC_VER) && !defined(__clang__)`.

Since `__m128` is not a class type in clang any overloads after a template definition will not be considered.

```c++
template<class T>
void foo(T) {}

template<class T>
void bar(T t) {
  foo(t);
}

void foo(__m128) {}

int main() {
  bar(_mm_setzero_ps());
}
```

With MSVC `foo(__m128)` will be selected but with clang `foo<__m128>()` will be selected since on clang `__m128` is a builtin type.

In general the takeaway is `__m128` is a builtin type on clang while a class type on MSVC.

[#pragma pointers_to_members]: https://msdn.microsoft.com/en-us/library/83cch5a6.aspx
[/vm]: https://msdn.microsoft.com/en-us/library/yad46a6z.aspx
[consistent with visual c++]: https://msdn.microsoft.com/en-us/library/wfa0edys.aspx
[frequently asked question]: https://clang.llvm.org/compatibility.html#dep_lookup
[pointer to a member of a virtual base class]: https://llvm.org/PR15713

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/MSVCCompatibility.html. Licence: Apache-2.0 with LLVM exceptions.
