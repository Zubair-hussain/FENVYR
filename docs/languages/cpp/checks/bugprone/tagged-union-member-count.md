# bugprone-tagged-union-member-count

Gives warnings for tagged unions, where the number of tags is
different from the number of data members inside the union.

A struct or a class is considered to be a tagged union if it has
exactly one union data member and exactly one enum data member and
any number of other data members that are neither unions or enums.
Furthermore, the types of the union and the enum members must
not come from system header files nor the `std` namespace.

Example:

```c++
enum Tags {
  Tag1,
  Tag2,
};

struct TaggedUnion { // warning: tagged union has more data members (3) than tags (2)
  enum Tags Kind;
  union {
    int I;
    float F;
    char *Str;
  } Data;
};
```

The following example illustrates the exception for unions and enums from
system header files and the `std` namespace.

```c++
#include <pthread.h>

struct NotTaggedUnion {
  enum MyEnum { MyEnumConstant1, MyEnumConstant2 } En;
  pthread_mutex_t Mutex;
};
```

The `pthread_mutex_t` type may be defined as a union behind a `typedef`,
in which case the check could mistake this type as a user-defined tagged union.
After all, it has exactly one enum data member and exactly one union data member.
To avoid false-positive cases originating from this, unions and enums from
system headers and the `std` namespace are ignored when pinpointing the
union part and the enum part of a potential user-defined tagged union.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/tagged-union-member-count.html. Licence: Apache-2.0 with LLVM exceptions.
