# Sanitizer special case list: Format

Ignorelists consist of entries, optionally grouped into sections. Empty lines
and lines starting with "#" are ignored.

**Note:** Prior to Clang 18, section names and entries described below use a variant of
regex where `*` is translated to `.*`. Clang 18
([D154014](https://reviews.llvm.org/D154014)) switches to glob and plans to remove
regex support in Clang 19.

For Clang 18, regex is supported if `#!special-case-list-v1` is the first
line of the file.

Many special case lists use `.` to indicate the literal character and do
not use regex metacharacters such as `(`, `)`. They are unaffected by the
regex to glob transition. For more details, see [this discourse post](https://discourse.llvm.org/t/use-glob-instead-of-regex-for-specialcaselists/71666).

Section names are globs written in square brackets that denote
which sanitizer the following entries apply to. For example, `[address]`
specifies AddressSanitizer while `[{cfi-vcall,cfi-icall}]` specifies Control
Flow Integrity virtual and indirect call checking. Entries without a section
will be placed under the `[*]` section applying to all enabled sanitizers.

Entries contain an entity type, followed by a colon and a glob,
specifying the names of the entities, optionally followed by an equals sign and
a tool-specific category, e.g. `fun:*ExampleFunc=example_category`.
Two generic entity types are `src` and
`fun`, which allow users to specify source files and functions, respectively.
Some sanitizer tools may introduce custom entity types and categories - refer to
tool-specific docs.

```bash
# Lines starting with # are ignored.
# Turn off checks for the source file
# Entries without sections are placed into [*] and apply to all sanitizers
src:path/to/source/file.c
src:*/source/file.c
# Turn off checks for this main file, including files included by it.
# Useful when the main file instead of an included file should be ignored.
mainfile:file.c
# Turn off checks for a particular functions (use mangled names):
fun:_Z8MyFooBarv
# Glob brace expansions and character ranges are supported
fun:bad_{foo,bar}
src:bad_source[1-9].c
# "*" matches zero or more characters
src:bad/sources/*
fun:*BadFunction*
# Specific sanitizer tools may introduce categories.
src:/special/path/*=special_sources
# Sections can be used to limit ignorelist entries to specific sanitizers
[address]
fun:*BadASanFunc*
# Section names are globs
[{cfi-vcall,cfi-icall}]
fun:*BadCfiCall
```

**Note:** By default, path matching (for `src` and `mainfile`) matches the query
path as-is. For example, a query with `./foo.c` will not match a rule
defined as `src:foo.c`.

Starting with version 3 (indicated by `#!special-case-list-v3`), leading
`./` is canonicalized (removed) from paths before matching. This means
a rule like `src:foo.c` will match both `foo.c` and `./foo.c`, while
a rule like `src:./foo.c` will no longer match.

Version 4 (indicated by `#!special-case-list-v4`) is a transition version
that maintains backward compatibility by matching both canonicalized and
non-canonicalized paths, but emits a warning if a match would be lost in
version 5 (i.e., if it only matches because of the deprecated leading `./`
in the rule).

Starting with version 5 (indicated by `#!special-case-list-v5`), backward
compatibility for leading `./` is dropped, matching version 3 behavior.

**Note:** By default, `src` and `mainfile` are matched against the filename as seen
by LLVM. On Windows, this might involve a mix of forward and backslashes as
file separators, and writing patterns to match both variants can be
inconvenient.

Starting with version 4 (indicated by `#!special-case-list-v4`), path matching
on Windows hosts is slash-agnostic: both forward slashes (`/`) and backslashes
(`\`) match either path separator in both patterns and paths.

**Note:** By default, entries without a preceding section header are placed under the
implicit `[*]` section, matching all sections.

Starting with version 6 (indicated by `#!special-case-list-v6`), entries
without a preceding section header are disallowed and result in a parse error.
Use an explicit section header such as `[address]` or `[*]` instead.

`mainfile` is similar to applying `-fno-sanitize=` to a set of files but
does not need plumbing into the build system. This works well for internal
linkage functions but has a caveat for C++ vague linkage functions.

C++ vague linkage functions (e.g. inline functions, template instantiations) are
deduplicated at link time. A function (in an included file) ignored by a
specific `mainfile` pattern may not be the prevailing copy picked by the
linker. Therefore, using `mainfile` requires caution. It may still be useful,
e.g. when patterns are picked in a way to ensure the prevailing one is ignored.
(There is action-at-a-distance risk.)

`mainfile` can be useful enabling a ubsan check for a large code base when
finding the direct stack frame triggering the failure for every failure is
difficult.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SanitizerSpecialCaseList.html. Licence: Apache-2.0 with LLVM exceptions.
