# Clang Language Extensions: Type Trait Primitives

Type trait primitives are special builtin constant expressions that can be used
by the standard C++ library to facilitate or simplify the implementation of
user-facing type traits in the `<type_traits>` header.

They are not intended to be used directly by user code because they are
implementation-defined and subject to change -- as such they're tied closely to
the supported set of system headers, currently:

- LLVM's own libc++
- GNU libstdc++
- The Microsoft standard C++ library

Clang supports the [GNU C++ type traits](https://gcc.gnu.org/onlinedocs/gcc/Type-Traits.html) and a subset of the
[Microsoft Visual C++ type traits](<https://msdn.microsoft.com/en-us/library/ms177194(v=VS.100).aspx>),
as well as nearly all of the
[Embarcadero C++ type traits](<http://docwiki.embarcadero.com/RADStudio/Rio/en/Type_Trait_Functions_(C%2B%2B11)_Index>).

The following type trait primitives are supported by Clang. Those traits marked
(C++) provide implementations for type traits specified by the C++ standard;
`__X(...)` has the same semantics and constraints as the corresponding
`std::X_t<...>` or `std::X_v<...>` type trait.

- `__array_rank(type)` (Embarcadero):
  Returns the number of levels of array in the type `type`:
  `0` if `type` is not an array type, and
  `__array_rank(element) + 1` if `type` is an array of `element`.
- `__array_extent(type, dim)` (Embarcadero):
  The `dim`'th array bound in the type `type`, or `0` if
  `dim >= __array_rank(type)`.
- `__builtin_is_implicit_lifetime` (C++, GNU, Microsoft)
- `__builtin_is_virtual_base_of` (C++, GNU, Microsoft)
- `__can_pass_in_regs` (C++)
  Returns whether a class can be passed in registers under the current
  ABI. This type can only be applied to unqualified class types.
  This is not a portable type trait.
- `__has_nothrow_assign` (GNU, Microsoft, Embarcadero):
  Deprecated, use `__is_nothrow_assignable` instead.
- `__has_nothrow_move_assign` (GNU, Microsoft):
  Deprecated, use `__is_nothrow_assignable` instead.
- `__has_nothrow_copy` (GNU, Microsoft):
  Deprecated, use `__is_nothrow_constructible` instead.
- `__has_nothrow_constructor` (GNU, Microsoft):
  Deprecated, use `__is_nothrow_constructible` instead.
- `__has_trivial_assign` (GNU, Microsoft, Embarcadero):
  Deprecated, use `__is_trivially_assignable` instead.
- `__has_trivial_move_assign` (GNU, Microsoft):
  Deprecated, use `__is_trivially_assignable` instead.
- `__has_trivial_copy` (GNU, Microsoft):
  Deprecated, use `__is_trivially_copyable` instead.
- `__has_trivial_constructor` (GNU, Microsoft):
  Deprecated, use `__is_trivially_constructible` instead.
- `__has_trivial_move_constructor` (GNU, Microsoft):
  Deprecated, use `__is_trivially_constructible` instead.
- `__has_trivial_destructor` (GNU, Microsoft, Embarcadero):
  Deprecated, use `__is_trivially_destructible` instead.
- `__has_unique_object_representations` (C++, GNU)
- `__has_virtual_destructor` (C++, GNU, Microsoft, Embarcadero)
- `__is_abstract` (C++, GNU, Microsoft, Embarcadero)
- `__is_aggregate` (C++, GNU, Microsoft)
- `__is_arithmetic` (C++, Embarcadero)
- `__is_array` (C++, Embarcadero)
- `__is_assignable` (C++, MSVC 2015)
- `__is_base_of` (C++, GNU, Microsoft, Embarcadero)
- `__is_bounded_array` (C++, GNU, Microsoft, Embarcadero)
- `__is_class` (C++, GNU, Microsoft, Embarcadero)
- `__is_complete_type(type)` (Embarcadero):
  Return `true` if `type` is a complete type.
  Warning: this trait is dangerous because it can return different values at
  different points in the same program.
- `__is_compound` (C++, Embarcadero)
- `__is_const` (C++, Embarcadero)
- `__is_constructible` (C++, MSVC 2013)
- `__is_convertible` (C++, Embarcadero)
- `__is_nothrow_convertible` (C++, GNU)
- `__is_convertible_to` (Microsoft):
  Synonym for `__is_convertible`.
- `__is_destructible` (C++, MSVC 2013)
- `__is_empty` (C++, GNU, Microsoft, Embarcadero)
- `__is_enum` (C++, GNU, Microsoft, Embarcadero)
- `__is_final` (C++, GNU, Microsoft)
- `__is_floating_point` (C++, Embarcadero)
- `__is_function` (C++, Embarcadero)
- `__is_fundamental` (C++, Embarcadero)
- `__is_integral` (C++, Embarcadero)
- `__is_interface_class` (Microsoft):
  Returns `false`, even for types defined with `__interface`.
- `__is_layout_compatible` (C++, GNU, Microsoft)
- `__is_literal` (Clang):
  Synonym for `__is_literal_type`.
- `__is_literal_type` (C++, GNU, Microsoft):
  Note, the corresponding standard trait was deprecated in C++17
  and removed in C++20.
- `__is_lvalue_reference` (C++, Embarcadero)
- `__is_member_object_pointer` (C++, Embarcadero)
- `__is_member_function_pointer` (C++, Embarcadero)
- `__is_member_pointer` (C++, Embarcadero)
- `__is_nothrow_assignable` (C++, MSVC 2013)
- `__is_nothrow_constructible` (C++, MSVC 2013)
- `__is_nothrow_destructible` (C++, MSVC 2013)
- `__is_object` (C++, Embarcadero)
- `__is_pod` (C++, GNU, Microsoft, Embarcadero):
  Note, the corresponding standard trait was deprecated in C++20.
- `__is_pointer` (C++, Embarcadero)
- `__is_pointer_interconvertible_base_of` (C++, GNU, Microsoft)
- `__is_polymorphic` (C++, GNU, Microsoft, Embarcadero)
- `__is_reference` (C++, Embarcadero)
- `__is_rvalue_reference` (C++, Embarcadero)
- `__is_same` (C++, Embarcadero)
- `__is_same_as` (GCC): Synonym for `__is_same`.
- `__is_scalar` (C++, Embarcadero)
- `__is_scoped_enum` (C++, GNU, Microsoft, Embarcadero)
- `__is_sealed` (Microsoft):
  Synonym for `__is_final`.
- `__is_signed` (C++, Embarcadero):
  Returns false for enumeration types, and returns true for floating-point
  types. Note, before Clang 10, returned true for enumeration types if the
  underlying type was signed, and returned false for floating-point types.
- `__is_standard_layout` (C++, GNU, Microsoft, Embarcadero)
- `__is_trivial` (C++, GNU, Microsoft, Embarcadero)
- `__is_trivially_assignable` (C++, GNU, Microsoft)
- `__is_trivially_constructible` (C++, GNU, Microsoft)
- `__is_trivially_copyable` (C++, GNU, Microsoft)
- `__is_trivially_destructible` (C++, MSVC 2013)
- `__is_trivially_relocatable` (Clang) (Deprecated,
  use `__builtin_is_cpp_trivially_relocatable` instead).
  Returns true if moving an object
  of the given type, and then destroying the source object, is known to be
  functionally equivalent to copying the underlying bytes and then dropping the
  source object on the floor. This is true of trivial types,
  C++26 relocatable types, and types which
  were made trivially relocatable via the `clang::trivial_abi` attribute.
  This trait is deprecated and should be replaced by
  `__builtin_is_cpp_trivially_relocatable`. Note, however, that it is generally
  unsafe to relocate a C++-relocatable type with `memcpy` or `memmove`;
  use `__builtin_trivially_relocate`.
- `__builtin_is_cpp_trivially_relocatable` (C++): Returns true if an object
  is trivially relocatable, as defined by the C++26 standard [meta.unary.prop].
  Note that when relocating the caller code should ensure that if the object is polymorphic,
  the dynamic type is of the most derived type. Padding bytes should not be copied.
- `__is_trivially_equality_comparable` (Clang): Returns true if comparing two
  objects of the provided type is known to be equivalent to comparing their
  object representations. Note that types containing padding bytes are never
  trivially equality comparable.
- `__is_unbounded_array` (C++, GNU, Microsoft, Embarcadero)
- `__is_union` (C++, GNU, Microsoft, Embarcadero)
- `__is_unsigned` (C++, Embarcadero):
  Returns false for enumeration types. Note, before Clang 13, returned true for
  enumeration types if the underlying type was unsigned.
- `__is_void` (C++, Embarcadero)
- `__is_volatile` (C++, Embarcadero)
- `__reference_binds_to_temporary(T, U)` (Clang): Determines whether a
  reference of type `T` bound to an expression of type `U` would bind to a
  materialized temporary object. If `T` is not a reference type, the result
  is false. Note this trait will also return false when the initialization of
  `T` from `U` is ill-formed.
  Deprecated, use `__reference_constructs_from_temporary`.
- `__reference_constructs_from_temporary(T, U)` (C++)
  Returns true if a reference `T` can be direct-initialized from a temporary of type
  a non-cv-qualified `U`.
- `__reference_converts_from_temporary(T, U)` (C++)
  : Returns true if a reference `T` can be copy-initialized from a temporary of type
    a non-cv-qualified `U`.
- `__underlying_type` (C++, GNU, Microsoft)
- `__builtin_lt_synthesizes_from_spaceship`, `__builtin_gt_synthesizes_from_spaceship`,
  `__builtin_le_synthesizes_from_spaceship`, `__builtin_ge_synthesizes_from_spaceship` (Clang):
  These builtins can be used to determine whether the corresponding operator is synthesized from a spaceship operator.
- (builtin-type-order)=
  `__builtin_type_order` (C++): Returns `std::strong_ordering::less` if `T` precedes `U` in an
  implementation-defined total ordering of all types, `std::strong_ordering::greater` if `U` precedes `T`,
  and `std::strong_ordering::equal` if they are the same type.
  The order is stable across translation units for a given platform/ABI.
- `__builtin_mangled_name(T)` (C++): Returns a `const char8_t*` pointing to a null-terminated string representing the
  mangled name of `T` for the target ABI. The returned string has static storage duration and can be used in constant
  expressions.

In addition, the following expression traits are supported:

- `__is_lvalue_expr(e)` (Embarcadero):
  Returns true if `e` is an lvalue expression.
  Deprecated, use `__is_lvalue_reference(decltype((e)))` instead.
- `__is_rvalue_expr(e)` (Embarcadero):
  Returns true if `e` is a prvalue expression.
  Deprecated, use `!__is_reference(decltype((e)))` instead.

There are multiple ways to detect support for a type trait `__X` in the
compiler, depending on the oldest version of Clang you wish to support.

- From Clang 10 onwards, `__has_builtin(__X)` can be used.

- From Clang 6 onwards, `!__is_identifier(__X)` can be used.

- From Clang 3 onwards, `__has_feature(X)` can be used, but only supports
  the following traits:

  - `__has_nothrow_assign`
  - `__has_nothrow_copy`
  - `__has_nothrow_constructor`
  - `__has_trivial_assign`
  - `__has_trivial_copy`
  - `__has_trivial_constructor`
  - `__has_trivial_destructor`
  - `__has_virtual_destructor`
  - `__is_abstract`
  - `__is_base_of`
  - `__is_class`
  - `__is_constructible`
  - `__is_convertible_to`
  - `__is_empty`
  - `__is_enum`
  - `__is_final`
  - `__is_literal`
  - `__is_standard_layout`
  - `__is_pod`
  - `__is_polymorphic`
  - `__is_sealed`
  - `__is_trivial`
  - `__is_trivially_assignable`
  - `__is_trivially_constructible`
  - `__is_trivially_copyable`
  - `__is_union`
  - `__underlying_type`

A simplistic usage example as might be seen in standard C++ headers follows:

```c++
#if __has_builtin(__is_convertible_to)
template<typename From, typename To>
struct is_convertible_to {
  static const bool value = __is_convertible_to(From, To);
};
#else
// Emulate type trait for compatibility with other compilers.
#endif
```

### `__builtin_structured_binding_size` (C++)

The `__builtin_structured_binding_size(T)` type trait returns
the *structured binding size* ([dcl.struct.bind]) of type `T`

This is equivalent to the size of the pack `p` in `auto&& [...p] = declval<T&>();`.
If the argument cannot be decomposed, `__builtin_structured_binding_size(T)`
is not a valid expression (`__builtin_structured_binding_size` is SFINAE-friendly).

builtin arrays, builtin SIMD vectors,
builtin complex types, *tuple-like* types, and decomposable class types
are decomposable types.

A type is considered a valid *tuple-like* if `std::tuple_size_v<T>` is a valid expression,
even if there is no valid `std::tuple_element` specialization or suitable
`get` function for that type.

```c++
template<std::size_t Idx, typename T>
requires (Idx < __builtin_structured_binding_size(T))
decltype(auto) constexpr get_binding(T&& obj) {
    auto && [...p] = std::forward<T>(obj);
    return p...[Idx];
}
struct S { int a = 0, b = 42; };
static_assert(__builtin_structured_binding_size(S) == 2);
static_assert(get_binding<1>(S{}) == 42);
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.
