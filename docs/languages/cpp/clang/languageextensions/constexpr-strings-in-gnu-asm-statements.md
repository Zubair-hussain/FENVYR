# Clang Language Extensions: Constexpr strings in GNU ASM statements

In C++11 mode (and greater), Clang supports specifying the template,
constraints, and clobber strings with a parenthesized constant expression
producing an object with the following member functions

```c++
constexpr const char* data() const;
constexpr size_t size() const;
```

such as `std::string`, `std::string_view`, `std::vector<char>`.
This mechanism follows the same rules as `static_assert` messages in
C++26, see `[dcl.pre]/p12`.

Query for this feature with `__has_extension(gnu_asm_constexpr_strings)`.

```c++
int foo() {
   asm((std::string_view("nop")) ::: (std::string_view("memory")));
}
```

### String literal encoding in ASM statements

On z/OS, where the system default encoding is IBM-1047 rather than UTF-8:

* A string literal used as the template string in an
  extended asm statement, as the instruction string in a basic asm statement,
  or as the string specifying the assembler name or register in an asm label or
  a global/local register variable declaration (such as `asm("...")` or
  `__asm__("...")`) is parsed and interpreted using the target system's default
  encoding (such as IBM-1047 on z/OS) rather than the literal encoding
  specified by `-fexec-charset=`. This ensures that escape sequences (such as
  octal or hexadecimal byte escapes) are interpreted as system/assembler code
  points. This does **not** apply to parenthesized
  constant expressions (see
  [Constexpr strings in GNU ASM statements](#constexpr-strings-in-gnu-asm-statements)),
  in which string literals are encoded according to the literal encoding
  specified by `-fexec-charset=`.

For example, on z/OS compiled with `-fexec-charset=UTF-8`:

```c++
constexpr std::string_view takeStringAndReturnEmptyStringView(const char *str) {
  return std::string_view();
}

int main(void) {
  // Template strings in asm statements are interpreted in the system encoding
  // (IBM-1047 on z/OS).
  asm("\t\x95\x96\x97"); // This generates a "nop" in IBM-1047

  // String literals within the constexpr expression are encoded in the
  // execution character set specified by -fexec-charset=.
  // With -fexec-charset=IBM-1047, the string below is diagnosed as invalid
  // because U+0130 cannot be represented in IBM-1047.
  // With -fexec-charset=UTF-8, the string below is valid.
  asm((takeStringAndReturnEmptyStringView("\N{LATIN CAPITAL LETTER I WITH DOT ABOVE}")));
}
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.
