# bugprone-tagged-union-member-count: How enum constants are counted

The main complicating factor when counting the number of enum constants is that
some of them might be auxiliary values that purposefully don't have a
corresponding union data member and are used for something else. For example
the last enum constant sometimes explicitly "points to" the last declared valid
enum constant or tracks how many enum constants have been declared.

For an illustration:

```c++
enum TagWithLast {
  Tag1 = 0,
  Tag2 = 1,
  Tag3 = 2,
  LastTag = 2
};

enum TagWithCounter {
  Tag1, // is 0
  Tag2, // is 1
  Tag3, // is 2
  TagCount, // is 3
};
```

The check counts the number of distinct values among the enum constants and not
the enum constants themselves. This way the enum constants that are essentially
just aliases of other enum constants are not included in the final count.

Handling of counting enum constants (ones like `TagCount` in the previous
code example) is done by decreasing the number of enum values by one if the name
of the last enum constant starts with a prefix or ends with a suffix specified in
`CountingEnumPrefixes`, `CountingEnumSuffixes` and it's value is
one less than the total number of distinct values in the enum.

When the final count is adjusted based on this heuristic then a diagnostic note
is emitted that shows which enum constant matched the criteria.

The heuristic can be disabled entirely (`EnableCountingEnumHeuristic`)
or configured to follow your naming convention (`CountingEnumPrefixes`,
`CountingEnumSuffixes`).
The strings specified in `CountingEnumPrefixes`,
`CountingEnumSuffixes` are matched case insensitively.

Example counts:

```c++
// Enum count is 3, because the value 2 is counted only once
enum TagWithLast {
  Tag1 = 0,
  Tag2 = 1,
  Tag3 = 2,
  LastTag = 2
};

// Enum count is 3, because TagCount is heuristically excluded
enum TagWithCounter {
  Tag1, // is 0
  Tag2, // is 1
  Tag3, // is 2
  TagCount, // is 3
};
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/tagged-union-member-count.html. Licence: Apache-2.0 with LLVM exceptions.
