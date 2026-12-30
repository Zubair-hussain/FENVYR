# modernize-loop-convert: MinConfidence option

### risky

In loops where the container expression is more complex than just a
reference to a declared expression (a variable, function, enum, etc.),
and some part of it appears elsewhere in the loop, we lower our confidence
in the transformation due to the increased risk of changing semantics.
Transformations for these loops are marked as `risky`, and thus will only
be converted if the minimum required confidence level is set to `risky`.

```c++
int arr[10][20];
int l = 5;

for (int j = 0; j < 20; ++j)
  int k = arr[l][j] + l; // using l outside arr[l] is considered risky

for (int i = 0; i < obj.getVector().size(); ++i)
  obj.foo(10); // using 'obj' is considered risky
```

See
`Range-based loops evaluate end() only once`
for an example of an incorrect transformation when the minimum required confidence
level is set to `risky`.

### reasonable (Default)

If a loop calls `.end()` or `.size()` after each iteration, the
transformation for that loop is marked as `reasonable`, and thus will
be converted if the required confidence level is set to `reasonable`
(default) or lower.

```c++
// using size() is considered reasonable
for (int i = 0; i < container.size(); ++i)
  cout << container[i];
```

### safe

Any other loops that do not match the above criteria to be marked as
`risky` or `reasonable` are marked `safe`, and thus will be converted
if the required confidence level is set to `safe` or lower.

```c++
int arr[] = {1,2,3};

for (int i = 0; i < 3; ++i)
  cout << arr[i];
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/modernize/loop-convert.html. Licence: Apache-2.0 with LLVM exceptions.
