# Clang Language Extensions: Specifying section names for global objects (#pragma clang section)

The `#pragma clang section` directive provides a means to assign section-names
to global variables, functions and static variables.

The section names can be specified as:

```c++
#pragma clang section bss="myBSS" data="myData" rodata="myRodata" relro="myRelro" text="myText"
```

The section names can be reverted back to default name by supplying an empty
string to the section kind, for example:

```c++
#pragma clang section bss="" data="" text="" rodata="" relro=""
```

The `#pragma clang section` directive obeys the following rules:

- The pragma applies to all global variable, statics and function declarations
  from the pragma to the end of the translation unit.
- The pragma clang section is enabled automatically, without need of any flags.
- This feature is only defined to work sensibly for ELF, Mach-O and COFF targets.
- If section name is specified through `_attribute_((section("myname")))`, then
  the attribute name gains precedence.
- Global variables that are initialized to zero will be placed in the named
  bss section, if one is present.
- The `#pragma clang section` directive does not try to infer section-kind
  from the name. For example, naming a section "`.bss.mySec`" does NOT mean
  it will be a bss section name.
- The decision about which section-kind applies to each global is taken in the back-end.
  Once the section-kind is known, appropriate section name, as specified by the user using
  `#pragma clang section` directive, is applied to that global.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.
