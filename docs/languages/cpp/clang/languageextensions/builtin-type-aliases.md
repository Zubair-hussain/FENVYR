# Clang Language Extensions: Builtin type aliases

Clang provides a few builtin aliases to improve the throughput of certain metaprogramming facilities.

### `__builtin_common_type`

```c++
template <template <class... Args> class BaseTemplate,
          template <class TypeMember> class HasTypeMember,
          class HasNoTypeMember,
          class... Ts>
using __builtin_common_type = ...;
```

This alias is used for implementing `std::common_type`. If `std::common_type` should contain a `type` member,
it is an alias to `HasTypeMember<TheCommonType>`. Otherwise it is an alias to `HasNoTypeMember`. The
`BaseTemplate` is usually `std::common_type`. `Ts` are the arguments to `std::common_type`.

### `__type_pack_element`

```c++
template <std::size_t Index, class... Ts>
using __type_pack_element = ...;
```

This alias returns the type at `Index` in the parameter pack `Ts`.

### `__make_integer_seq`

```c++
template <template <class IntSeqT, IntSeqT... Ints> class IntSeq, class T, T N>
using __make_integer_seq = ...;
```

This alias returns `IntSeq` instantiated with `IntSeqT = T` and `Ints` being the pack `0, ..., N - 1`.

### `__builtin_dedup_pack`

```c++
template <class... Ts>
using __builtin_dedup_pack = ...;
```

This alias takes a template parameter pack `Ts` and produces a new unexpanded pack containing the unique types
from `Ts`, with the order of the first occurrence of each type preserved.
It is useful in template metaprogramming to normalize type lists.

The resulting pack can be expanded in contexts like template argument lists or base specifiers.

**Example of Use**:

```c++
template <typename...> struct TypeList;

// The resulting type is TypeList<int, double, char>
template <typename ...ExtraTypes>
using MyTypeList = TypeList<__builtin_dedup_pack<int, double, int, char, double, ExtraTypes...>...>;
```

**Limitations**:

- This builtin can only be used inside a template.
- The resulting pack is currently only supported for expansion in template argument lists and base specifiers.
- This builtin cannot be assigned to a template template parameter.

### `__builtin_sort_pack`

```c++
template <class... Ts>
using __builtin_sort_pack = ...;
```

This alias takes a template parameter pack `Ts` and produces a new unexpanded pack containing the same types
sorted by [`__builtin_type_order`](#builtin-type-order).

The resulting pack can be expanded in contexts like template argument lists or base specifiers.

**Example of Use**:

```c++
template <typename...> struct TypeList;

// Combined with `__builtin_dedup_pack` to canonicalize a type list.
template <typename ...ExtraTypes>
using MyTypeList = TypeList<
    __builtin_sort_pack<__builtin_dedup_pack<int, double, ExtraTypes...>...>...>;
```

**Limitations**:

- This builtin can only be used inside a template.
- The resulting pack is currently only supported for expansion in template argument lists and base specifiers.
- This builtin cannot be assigned to a template template parameter.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.
