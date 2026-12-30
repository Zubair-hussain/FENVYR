# modernize-use-auto: Iterators

Iterator type specifiers tend to be long and used frequently, especially in
loop constructs. Since the functions generating iterators have a common format,
the type specifier can be replaced without obscuring the meaning of code while
improving readability and maintainability.

```c++
for (std::vector<int>::iterator I = my_container.begin(),
                                E = my_container.end();
     I != E; ++I) {
}

// becomes

for (auto I = my_container.begin(), E = my_container.end(); I != E; ++I) {
}
```

The check will only replace iterator type-specifiers when all of the following
conditions are satisfied:

- The iterator is for one of the standard containers in `std` namespace:

  - `array`
  - `deque`
  - `forward_list`
  - `list`
  - `vector`
  - `map`
  - `multimap`
  - `set`
  - `multiset`
  - `unordered_map`
  - `unordered_multimap`
  - `unordered_set`
  - `unordered_multiset`
  - `queue`
  - `priority_queue`
  - `stack`

- The iterator is one of the possible iterator types for standard containers:

  - `iterator`
  - `reverse_iterator`
  - `const_iterator`
  - `const_reverse_iterator`

- In addition to using iterator types directly, typedefs or other ways of
  referring to those types are also allowed. However, implementation-specific
  types for which a type like `std::vector<int>::iterator` is itself a
  typedef will not be transformed. Consider the following examples:

```c++
// The following direct uses of iterator types will be transformed.
std::vector<int>::iterator I = MyVec.begin();
{
  using namespace std;
  list<int>::iterator I = MyList.begin();
}

// The type specifier for J would transform to auto since it's a typedef
// to a standard iterator type.
typedef std::map<int, std::string>::const_iterator map_iterator;
map_iterator J = MyMap.begin();

// The following implementation-specific iterator type for which
// std::vector<int>::iterator could be a typedef would not be transformed.
__gnu_cxx::__normal_iterator<int*, std::vector> K = MyVec.begin();
```

- The initializer for the variable being declared is not a braced initializer
  list. Otherwise, use of `auto` would cause the type of the variable to be
  deduced as `std::initializer_list`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/modernize/use-auto.html. Licence: Apache-2.0 with LLVM exceptions.
