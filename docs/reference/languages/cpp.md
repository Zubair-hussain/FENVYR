# C++ support in Fenvyr

[Documentation](../README.md) · Languages

Files: `.cc, .cpp, .cxx, .c++, .hpp, .hh, .hxx, .ipp`

## Finding errors

With clang or gcc, Fenvyr runs the real checker. Without it, only built-in checks run, and Fenvyr says so.

The compiler checks for C, C++, Java and TypeScript types are written and their output parsers are tested, but they have not been run against the real compilers yet.

## Audit rules

- [C001: gets() cannot limit how much it reads](../audit/c001-gets-cannot-limit-how-much-it-reads.md) (high)
- [C002: Copy with no size limit](../audit/c002-copy-with-no-size-limit.md) (high)
- [C003: Format string comes from a variable](../audit/c003-format-string-comes-from-a-variable.md) (high)
- [C004: Runs a shell command](../audit/c004-runs-a-shell-command.md) (high)
- [C005: scanf %s has no width limit](../audit/c005-scanf-s-has-no-width-limit.md) (medium)
- [C006: realloc result overwrites the only pointer](../audit/c006-realloc-result-overwrites-the-only-pointer.md) (medium)
- [C007: rand() is predictable](../audit/c007-rand-is-predictable.md) (medium)
- [C008: Predictable temporary file name](../audit/c008-predictable-temporary-file-name.md) (medium)
- [C009: Allocation size may overflow](../audit/c009-allocation-size-may-overflow.md) (low)
- [X002: Private key in the project](../audit/x002-private-key-in-the-project.md) (critical)
- [X003: Service key in the project](../audit/x003-service-key-in-the-project.md) (critical)
- [X004: Password written in the code](../audit/x004-password-written-in-the-code.md) (high)
