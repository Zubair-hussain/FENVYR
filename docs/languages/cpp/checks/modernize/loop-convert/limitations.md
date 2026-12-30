# modernize-loop-convert: Limitations

There are certain situations where the tool may erroneously perform
transformations that remove information and change semantics. Users of the tool
should be aware of the behavior and limitations of the check outlined by
the cases below.

### Comments inside loop headers

Comments inside the original loop header are ignored and deleted when
transformed.

```c++
for (int i = 0; i < N; /* This will be deleted */ ++i) { }
```

### Range-based loops evaluate end() only once

The C++11 range-based for loop calls `.end()` only once during the
initialization of the loop. If in the original loop `.end()` is called after
each iteration the semantics of the transformed loop may differ.

```c++
// The following is semantically equivalent to the C++11 range-based for loop,
// therefore the semantics of the header will not change.
for (iterator it = container.begin(), e = container.end(); it != e; ++it) { }

// Instead of calling .end() after each iteration, this loop will be
// transformed to call .end() only once during the initialization of the loop,
// which may affect semantics.
for (iterator it = container.begin(); it != container.end(); ++it) { }
```

As explained above, calling member functions of the container in the body
of the loop is considered `risky`. If the called member function modifies the
container the semantics of the converted loop will differ due to `.end()`
being called only once.

```c++
bool flag = false;
for (vector<T>::iterator it = vec.begin(); it != vec.end(); ++it) {
  // Add a copy of the first element to the end of the vector.
  if (!flag) {
    // This line makes this transformation 'risky'.
    vec.push_back(*it);
    flag = true;
  }
  cout << *it;
}
```

The original code above prints out the contents of the container including the
newly added element while the converted loop, shown below, will only print the
original contents and not the newly added element.

```c++
bool flag = false;
for (auto & elem : vec) {
  // Add a copy of the first element to the end of the vector.
  if (!flag) {
    // This line makes this transformation 'risky'
    vec.push_back(elem);
    flag = true;
  }
  cout << elem;
}
```

Semantics will also be affected if `.end()` has side effects. For example, in
the case where calls to `.end()` are logged the semantics will change in the
transformed loop if `.end()` was originally called after each iteration.

```c++
iterator end() {
  num_of_end_calls++;
  return container.end();
}
```

### Overloaded operator->() with side effects

Similarly, if `operator->()` was overloaded to have side effects, such as
logging, the semantics will change. If the iterator's `operator->()` was used
in the original loop it will be replaced with `<container element>.<member>`
instead due to the implicit dereference as part of the range-based for loop.
Therefore any side effect of the overloaded `operator->()` will no longer be
performed.

```c++
for (iterator it = c.begin(); it != c.end(); ++it) {
  it->func(); // Using operator->()
}
// Will be transformed to:
for (auto & elem : c) {
  elem.func(); // No longer using operator->()
}
```

### Pointers and references to containers

While most of the check's risk analysis is dedicated to determining whether
the iterator or container was modified within the loop, it is possible to
circumvent the analysis by accessing and modifying the container through a
pointer or reference.

If the container were directly used instead of using the pointer or reference
the following transformation would have only been applied at the `risky`
level since calling a member function of the container is considered `risky`.
The check cannot identify expressions associated with the container that are
different than the one used in the loop header, therefore the transformation
below ends up being performed at the `safe` level.

```c++
vector<int> vec;

vector<int> *ptr = &vec;
vector<int> &ref = vec;

for (vector<int>::iterator it = vec.begin(), e = vec.end(); it != e; ++it) {
  if (!flag) {
    // Accessing and modifying the container is considered risky, but the risk
    // level is not raised here.
    ptr->push_back(*it);
    ref.push_back(*it);
    flag = true;
  }
}
```

### OpenMP

As range-based for loops are only available since OpenMP 5, this check should
not be used on code with a compatibility requirement of OpenMP prior to
version 5. It is **intentional** that this check does not make any attempts to
exclude incorrect diagnostics on OpenMP for loops prior to OpenMP 5.

To prevent this check to be applied (and to break) OpenMP for loops
but still be applied to non-OpenMP for loops the usage of `NOLINT`
(see `clang-tidy-nolint`) on the specific for loops is recommended.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/modernize/loop-convert.html. Licence: Apache-2.0 with LLVM exceptions.
