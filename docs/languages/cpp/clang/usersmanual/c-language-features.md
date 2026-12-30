# Clang Compiler User's Manual: C Language Features

The support for standard C in Clang is mostly feature-complete, see the [C
status page](https://clang.llvm.org/c_status.html) for more details.

### Extensions supported by clang

See `LanguageExtensions`.

### Differences between various standard modes

clang supports the `-std` option, which changes what language mode clang uses.
The supported modes for C are c89, gnu89, iso9899:199409 (for C95), c99, gnu99, c11, gnu11, c17,
gnu17, c23, gnu23, c2y, gnu2y, and various aliases for those modes. If no `-std`
option is specified, clang defaults to gnu17 mode. Many C99 and C11 features
are supported in earlier modes as a conforming extension, with a warning. Use
`-pedantic-errors` to request an error if a feature from a later standard
revision is used in an earlier mode.

Differences between all `c*` and `gnu*` modes:

- `c*` modes define "`__STRICT_ANSI__`".
- Target-specific defines not prefixed by underscores, like `linux`,
  are defined in `gnu*` modes.
- Trigraphs default to being off in `gnu*` modes; they can be enabled
  by the `-trigraphs` option.
- The parser recognizes `asm` and `typeof` as keywords in `gnu*` modes;
  the variants `__asm__` and `__typeof__` are recognized in all modes.
- The parser recognizes `inline` as a keyword in `gnu*` mode, in
  addition to recognizing it in the `*99` and later modes for which it is
  part of the ISO C standard. The variant `__inline__` is recognized in all
  modes.
- The Apple "blocks" extension is recognized by default in `gnu*` modes
  on some platforms; it can be enabled in any mode with the `-fblocks`
  option.

Differences between `*89` and `*94` modes:

- Digraphs are not recognized in c89 mode.

Differences between `*94` and `*99` modes:

- The `*99` modes default to implementing `inline` / `__inline__`
  as specified in C99, while the `*89` modes implement the GNU version.
  This can be overridden for individual functions with the `__gnu_inline__`
  attribute.
- The scope of names defined inside a `for`, `if`, `switch`, `while`,
  or `do` statement is different. (example: `if ((struct x {int x;}*)0) {}`.)
- `__STDC_VERSION__` is not defined in `*89` modes.
- `inline` is not recognized as a keyword in `c89` mode.
- `restrict` is not recognized as a keyword in `*89` modes.
- Commas are allowed in integer constant expressions in `*99` modes.
- Arrays which are not lvalues are not implicitly promoted to pointers
  in `*89` modes.
- Some warnings are different.

Differences between `*99` and `*11` modes:

- Warnings for use of C11 features are disabled.
- `__STDC_VERSION__` is defined to `201112L` rather than `199901L`.

Differences between `*11` and `*17` modes:

- `__STDC_VERSION__` is defined to `201710L` rather than `201112L`.

Differences between `*17` and `*23` modes:

- `__STDC_VERSION__` is defined to `202311L` rather than `201710L`.
- `nullptr` and `nullptr_t` are supported, only in `*23` mode.
- `ATOMIC_VAR_INIT` is removed from `*23` mode.
- `bool`, `true`, `false`, `alignas`, `alignof`, `static_assert`,
  and `thread_local` are now first-class keywords, only in `*23` mode.
- `typeof` and `typeof_unqual` are supported, only `*23` mode.
- Bit-precise integers (`_BitInt(N)`) are supported by default in `*23`
  mode, and as an extension in `*17` and earlier modes.
- `[[]]` attributes are supported by default in `*23` mode, and as an
  extension in `*17` and earlier modes.

Differences between `*23` and `*2y` modes:

- `__STDC_VERSION__` is defined to `202400L` rather than `202311L`.

### GCC extensions not implemented yet

clang tries to be compatible with gcc as much as possible, but some gcc
extensions are not implemented:

- clang does not support decimal floating point types (`_Decimal32` and
  friends) yet.
- clang only supports global register variables when the register specified
  is non-allocatable (e.g. the stack pointer). Support for general global
  register variables is unlikely to be implemented soon because it requires
  additional LLVM backend support.
- clang does not support static initialization of flexible array
  members. This appears to be a rarely used extension, but could be
  implemented pending user demand.
- clang does not support
  `__builtin_va_arg_pack`/`__builtin_va_arg_pack_len`. This is
  used rarely, but in some potentially interesting places, like the
  glibc headers, so it may be implemented pending user demand. Note
  that because clang pretends to be like GCC 4.2, and this extension
  was introduced in 4.3, the glibc headers will not try to use this
  extension with clang at the moment.

This is not a complete list; if you find an unsupported extension
missing from this list, please file a [feature request](https://github.com/llvm/llvm-project/issues/).
This list currently excludes C++; see `C++ Language Features`. Also,
this list does not include bugs in mostly-implemented features; please see the
[issues list](https://github.com/llvm/llvm-project/issues/) for known existing
bugs.

### Intentionally unsupported GCC extensions

- clang does not support the gcc extension that allows variable-length
  arrays in structures. This is for a few reasons: one, it is tricky to
  implement, two, the extension is completely undocumented, and three,
  the extension appears to be rarely used. Note that clang *does*
  support flexible array members (arrays with a zero or unspecified
  size at the end of a structure).

- GCC accepts many expression forms that are not valid integer constant
  expressions in bit-field widths, enumerator constants, case labels,
  and in array bounds at global scope. Clang also accepts additional
  expression forms in these contexts, but constructs that GCC accepts due to
  simplifications GCC performs while parsing, such as `x - x` (where `x` is a
  variable) will likely never be accepted by Clang.

- clang does not support `__builtin_apply` and friends; this extension
  is extremely obscure and difficult to implement reliably.

- clang does not support the gcc extension for forward-declaring
  function parameters.

- clang does not support nested functions; this is a complex feature which is
  infrequently used, so it is unlikely to be implemented. In C++11 it can be
  emulated by assigning lambda functions to local variables, e.g:

  ```cpp
  auto const local_function = [&](int parameter) {
    // Do something
  };
  ...
  local_function(1);
  ```

### Microsoft extensions

clang has support for many extensions from Microsoft Visual C++. To enable these
extensions, use the `-fms-extensions` command-line option. This is the default
for Windows targets. Clang does not implement every pragma or declspec provided
by MSVC, but the popular ones, such as `__declspec(dllexport)` and `#pragma
comment(lib)` are well supported.

clang has a `-fms-compatibility` flag that makes clang accept enough
invalid C++ to be able to parse most Microsoft headers. For example, it
allows [unqualified lookup of dependent base class members](https://clang.llvm.org/compatibility.html#dep_lookup_bases), which is
a common compatibility issue with clang. This flag is enabled by default
for Windows targets.

`-fdelayed-template-parsing` lets clang delay parsing of function template
definitions until the end of a translation unit. This flag is enabled by
default for Windows targets.

For compatibility with existing code that compiles with MSVC, clang defines the
`_MSC_VER` and `_MSC_FULL_VER` macros. When on Windows, these default to
either the same value as the currently installed version of cl.exe, or `1933`
and `193300000` (respectively). The `-fms-compatibility-version=` flag
overrides these values. It accepts a dotted version tuple, such as 19.00.23506.
Changing the MSVC compatibility version makes clang behave more like that
version of MSVC. For example, `-fms-compatibility-version=19` will enable
C++14 features and define `char16_t` and `char32_t` as builtin types.

For compatibility with existing MSVC behavior, `-fms-compatibility` also
implicitly enables several other options, including `-fno-strict-aliasing`,
`-fwrapv` and `-fdelayed-template-parsing`. When MSVC compatibility is
set to a version earlier than 19, it also enables `-fno-threadsafe-statics`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/UsersManual.html. Licence: Apache-2.0 with LLVM exceptions.
