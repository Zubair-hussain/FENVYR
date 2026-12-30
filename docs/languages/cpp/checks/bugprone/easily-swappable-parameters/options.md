# bugprone-easily-swappable-parameters: Options

### Extension/relaxation options

Relaxation (or extension) options can be used to broaden the scope of the
analysis and fine-tune the enabling of more mixes between types.
Some mixes may depend on coding style or preference specific to a project,
however, it should be noted that enabling *all* of these relaxations model the
way of mixing at call sites the most.
These options are expected to make the check report for more functions, and
report longer mixable ranges.

**`QualifiersMix`**

Whether to consider parameters of some *cvr-qualified* `T` and a
differently *cvr-qualified* `T` (i.e. `T` and `const T`, `const T`
and `volatile T`, etc.) mixable between one another.
If `false`, the check will consider differently qualified types unmixable.
`True` turns the warnings on.
Defaults to `false`.

The following example produces a diagnostic only if `QualifiersMix` is
enabled:

```c++
void *memcpy(const void *Destination, void *Source, std::size_t N) { /* ... */ }
```

**`ModelImplicitConversions`**

Whether to consider parameters of type `T` and `U` mixable if there
exists an implicit conversion from `T` to `U` and `U` to `T`.
If `false`, the check will not consider implicitly convertible types for
mixability.
`True` turns warnings for implicit conversions on.
Defaults to `true`.

The following examples produce a diagnostic only if
`ModelImplicitConversions` is enabled:

```c++
void fun(int Int, double Double) { /* ... */ }
void compare(const char *CharBuf, std::string String) { /* ... */ }
```

**Note:** Changing the qualifiers of an expression's type (e.g. from `int` to
`const int`) is defined as an *implicit conversion* in the C++
Standard.
However, the check separates this decision-making on the mixability of
differently qualified types based on whether `QualifiersMix` was
enabled.

For example, the following code snippet will only produce a diagnostic
if **both** `QualifiersMix` and `ModelImplicitConversions` are enabled:

```c++
void fun2(int Int, const double Double) { /* ... */ }
```

### Filtering options

Filtering options can be used to lessen the size of the diagnostics emitted by
the checker, whether the aim is to ignore certain constructs or dampen the
noisiness.

**`MinimumLength`**

The minimum length required from an adjacent parameter sequence to be
diagnosed.
Defaults to `2`.
Might be any positive integer greater or equal to `2`.
If `0` or `1` is given, the default value `2` will be used instead.

For example, if `3` is specified, the examples above will not be matched.

**`IgnoredParameterNames`**

The list of parameter **names** that should never be considered part of a
swappable adjacent parameter sequence.
The value is a `;`-separated list of names.
To ignore unnamed parameters, add `""` to the list verbatim (not the
empty string, but the two quotes, potentially escaped!).
**This option is case-sensitive!**

By default, the following parameter names, and their Uppercase-initial
variants are ignored:
`""` (unnamed parameters), `iterator`, `begin`, `end`, `first`, `last`,
`lhs`, `rhs`.

**`IgnoredParameterTypeSuffixes`**

The list of parameter **type name suffixes** that should never be
considered part of a swappable adjacent parameter sequence.
Parameters which type, as written in the source code, end with an element
of this option will be ignored.
The value is a `;`-separated list of names.
**This option is case-sensitive!**

By default, the following, and their lowercase-initial variants are ignored:
`bool`, `It`, `Iterator`, `InputIt`, `ForwardIt`, `BidirIt`, `RandomIt`,
`random_iterator`, `ReverseIt`, `reverse_iterator`,
`reverse_const_iterator`, `RandomIt`, `random_iterator`, `ReverseIt`,
`reverse_iterator`, `reverse_const_iterator`, `Const_Iterator`,
`ConstIterator`, `const_reverse_iterator`, `ConstReverseIterator`.
In addition, `_Bool` (but not `_bool`) is also part of the default value.

**`SuppressParametersUsedTogether`**

Suppresses diagnostics about parameters that are used together or in a
similar fashion inside the function's body.
Defaults to `true`.
Specifying `false` will turn off the heuristics.

Currently, the following heuristics are implemented which will suppress the
warning about the parameter pair involved:

- The parameters are used in the same expression, e.g. `f(a, b)` or
  `a < b`.

- The parameters are further passed to the same function to the same
  parameter of that function, of the same overload.
  E.g. `f(a, 1)` and `f(b, 2)` to some `f(T, int)`.

  ```
  The check does not perform path-sensitive analysis, and as such,
  "same function" in this context means the same function declaration.
  If the same member function of a type on two distinct instances are
  called with the parameters, it will still be regarded as
  "same function".
  ```

- The same member field is accessed, or member method is called of the
  two parameters, e.g. `a.foo()` and `b.foo()`.

- Separate `return` statements return either of the parameters on
  different code paths.

**`NamePrefixSuffixSilenceDissimilarityThreshold`**

The number of characters two parameter names might be different on *either*
the head or the tail end with the rest of the name the same so that the
warning about the two parameters are silenced.
Defaults to `1`.
Might be any positive integer.
If `0`, the filtering heuristic based on the parameters' names is turned
off.

This option can be used to silence warnings about parameters where the
naming scheme indicates that the order of those parameters do not matter.

For example, the parameters `LHS` and `RHS` are 1-dissimilar suffixes
of each other: `L` and `R` is the different character, while `HS`
is the common suffix.
Similarly, parameters `text1, text2, text3` are 1-dissimilar prefixes
of each other, with the numbers at the end being the dissimilar part.
If the value is at least `1`, such cases will not be reported.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/easily-swappable-parameters.html. Licence: Apache-2.0 with LLVM exceptions.
