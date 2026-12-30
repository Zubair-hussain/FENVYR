# bugprone-unsafe-functions: Unsafe functions

The following functions are reported if `ReportDefaultFunctions`
is enabled.

If *Annex K.* is available, a replacement from *Annex K.* is suggested for the
following functions:

`asctime`, `asctime_r`, `bsearch`, `ctime`, `fopen`, `fprintf`,
`freopen`, `fscanf`, `fwprintf`, `fwscanf`, `getenv`, `gets`,
`gmtime`, `localtime`, `mbsrtowcs`, `mbstowcs`, `memcpy`,
`memmove`, `memset`, `printf`, `qsort`, `scanf`, `snprintf`,
`sprintf`, `sscanf`, `strcat`, `strcpy`, `strerror`, `strlen`,
`strncat`, `strncpy`, `strtok`, `swprintf`, `swscanf`, `vfprintf`,
`vfscanf`, `vfwprintf`, `vfwscanf`, `vprintf`, `vscanf`,
`vsnprintf`, `vsprintf`, `vsscanf`, `vswprintf`, `vswscanf`,
`vwprintf`, `vwscanf`, `wcrtomb`, `wcscat`, `wcscpy`,
`wcslen`, `wcsncat`, `wcsncpy`, `wcsrtombs`, `wcstok`, `wcstombs`,
`wctomb`, `wmemcpy`, `wmemmove`, `wprintf`, `wscanf`.

If *Annex K.* is not available, replacements are suggested only for the
following functions from the previous list:

- `asctime`, `asctime_r`, suggested replacement: `strftime`
- `gets`, suggested replacement: `fgets`

The following functions are always checked, regardless of *Annex K*
availability:

- `rewind`, suggested replacement: `fseek`
- `setbuf`, suggested replacement: `setvbuf`
- `std::get_temporary_buffer`, suggested replacement: "plain" allocation
  with `operator new[]`

If `ReportMoreUnsafeFunctions` is enabled,
the following functions are also checked:

- `bcmp`, suggested replacement: `memcmp`
- `bcopy`, suggested replacement: `memcpy_s` if *Annex K* is available,
  or `memcpy`
- `bzero`, suggested replacement: `memset_s` if *Annex K* is available,
  or `memset`
- `getpw`, suggested replacement: `getpwuid`
- `vfork`, suggested replacement: `posix_spawn`

Although mentioned in the associated CERT rules, the following functions are
**ignored** by the check:

`atof`, `atoi`, `atol`, `atoll`, `tmpfile`.

The availability of *Annex K* is determined based on the following macros:

- `__STDC_LIB_EXT1__`: feature macro, which indicates the presence of
  *Annex K. "Bounds-checking interfaces"* in the library implementation
- `__STDC_WANT_LIB_EXT1__`: user-defined macro, which indicates that the
  user requests the functions from *Annex K.* to be defined.

Both macros have to be defined to suggest replacement functions from *Annex K.*
`__STDC_LIB_EXT1__` is defined by the library implementation, and
`__STDC_WANT_LIB_EXT1__` must be defined to `1` by the user **before**
including any system headers.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/unsafe-functions.html. Licence: Apache-2.0 with LLVM exceptions.
