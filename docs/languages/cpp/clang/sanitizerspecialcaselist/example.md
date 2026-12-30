# Sanitizer special case list: Example

```bash
$ cat foo.c
#include <stdlib.h>
void bad_foo() {
  int *a = (int*)malloc(40);
  a[10] = 1;
  free(a);
}
int main() { bad_foo(); }
$ cat ignorelist.txt
# Ignore reports from bad_foo function.
fun:bad_foo
$ clang -fsanitize=address foo.c ; ./a.out
# AddressSanitizer prints an error report.
$ clang -fsanitize=address -fsanitize-ignorelist=ignorelist.txt foo.c ; ./a.out
# No error report here.
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SanitizerSpecialCaseList.html. Licence: Apache-2.0 with LLVM exceptions.
