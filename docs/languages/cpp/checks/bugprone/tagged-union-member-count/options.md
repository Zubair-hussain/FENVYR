# bugprone-tagged-union-member-count: Options

**`EnableCountingEnumHeuristic`**

This option enables or disables the counting enum heuristic.
It uses the prefixes and suffixes specified in the options
`CountingEnumPrefixes`, `CountingEnumSuffixes` to find counting enum constants by
using them for prefix and suffix matching.

Default is `true`.

When `EnableCountingEnumHeuristic` is `false`:

```c++
enum TagWithCounter {
  Tag1,
  Tag2,
  Tag3,
  TagCount,
};

struct TaggedUnion {
  TagWithCounter Kind;
  union {
    int A;
    long B;
    char *Str;
    float F;
  } Data;
};
```

When `EnableCountingEnumHeuristic` is `true`:

```c++
enum TagWithCounter {
  Tag1,
  Tag2,
  Tag3,
  TagCount,
};

struct TaggedUnion { // warning: tagged union has more data members (4) than tags (3)
  TagWithCounter Kind;
  union {
    int A;
    long B;
    char *Str;
    float F;
  } Data;
};
```

**`CountingEnumPrefixes`**

See `CountingEnumSuffixes` below.

**`CountingEnumSuffixes`**

`CountingEnumPrefixes` and `CountingEnumSuffixes` are lists of semicolon
separated strings that are used to search for possible counting enum constants.
These strings are matched case insensitively as prefixes and suffixes
respectively on the names of the enum constants.
If `EnableCountingEnumHeuristic` is `false` then these options do nothing.

The default value of `CountingEnumSuffixes` is
`count` and of
`CountingEnumPrefixes` is the empty string.

When `EnableCountingEnumHeuristic` is `true` and
`CountingEnumSuffixes` is `count;size`:

```c++
enum TagWithCounterCount {
  Tag1,
  Tag2,
  Tag3,
  TagCount,
};

struct TaggedUnionCount { // warning: tagged union has more data members (4) than tags (3)
  TagWithCounterCount Kind;
  union {
    int A;
    long B;
    char *Str;
    float F;
  } Data;
};

enum TagWithCounterSize {
  Tag11,
  Tag22,
  Tag33,
  TagSize,
};

struct TaggedUnionSize { // warning: tagged union has more data members (4) than tags (3)
  TagWithCounterSize Kind;
  union {
    int A;
    long B;
    char *Str;
    float F;
  } Data;
};
```

When `EnableCountingEnumHeuristic` is `true` and
`CountingEnumPrefixes` is `maxsize;last_`

```c++
enum TagWithCounterLast {
  Tag1,
  Tag2,
  Tag3,
  last_tag,
};

struct TaggedUnionLast { // warning: tagged union has more data members (4) than tags (3)
  TagWithCounterLast tag;
  union {
    int I;
    short S;
    char *C;
    float F;
  } Data;
};

enum TagWithCounterMaxSize {
  Tag1,
  Tag2,
  Tag3,
  MaxSizeTag,
};

struct TaggedUnionMaxSize { // warning: tagged union has more data members (4) than tags (3)
  TagWithCounterMaxSize tag;
  union {
    int I;
    short S;
    char *C;
    float F;
  } Data;
};
```

**`StrictMode`**

When enabled, the check will also give a warning, when the number of tags
is greater than the number of union data members.

Default is `false`.

When `StrictMode` is `false`:

```c++
struct TaggedUnion {
  enum {
    Tag1,
    Tag2,
    Tag3,
  } Tags;
  union {
    int I;
    float F;
  } Data;
};
```

When `StrictMode` is `true`:

```c++
struct TaggedUnion { // warning: tagged union has fewer data members (2) than tags (3)
  enum {
    Tag1,
    Tag2,
    Tag3,
  } Tags;
  union {
    int I;
    float F;
  } Data;
};
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/tagged-union-member-count.html. Licence: Apache-2.0 with LLVM exceptions.
