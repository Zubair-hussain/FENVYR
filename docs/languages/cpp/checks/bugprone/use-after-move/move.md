# bugprone-use-after-move: Move

The check currently only considers calls of `std::move` on local variables or
function parameters. It does not check moves of member variables or global
variables.

Any call of `std::move` on a variable is considered to cause a move of that
variable, even if the result of `std::move` is not passed to an rvalue
reference parameter.

This means that the check will flag a use-after-move even on a type that does
not define a move constructor or move assignment operator. This is intentional.
Developers may use `std::move` on such a type in the expectation that the
type will add move semantics in the future. If such a `std::move` has the
potential to cause a use-after-move, we want to warn about it even if the type
does not implement move semantics yet.

Furthermore, if the result of `std::move` *is* passed to an rvalue reference
parameter, this will always be considered to cause a move, even if the function
that consumes this parameter does not move from it, or if it does so only
conditionally. For example, in the following situation, the check will assume
that a move always takes place:

```c++
std::vector<std::string> messages;
void f(std::string &&str) {
  // Only remember the message if it isn't empty.
  if (!str.empty()) {
    messages.emplace_back(std::move(str));
  }
}
std::string str = "";
f(std::move(str));
```

The check will assume that the last line causes a move, even though, in this
particular case, it does not. Again, this is intentional.

There is one special case: A call to `std::move` inside a `try_emplace`
call is conservatively assumed not to move. This is to avoid spurious warnings,
as the check has no way to reason about the `bool` returned by `try_emplace`.

When analyzing the order in which moves, uses and reinitializations happen (see
section [Unsequenced moves, uses, and
reinitializations](#unsequenced-moves-uses-and-reinitializations)), the move is
assumed
to occur in whichever function the result of the `std::move` is passed to.

The check also handles perfect-forwarding with `std::forward` so the
following code will also trigger a use-after-move warning.

```c++
void consume(int);

void f(int&& i) {
  consume(std::forward<int>(i));
  consume(std::forward<int>(i)); // use-after-move
}
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/use-after-move.html. Licence: Apache-2.0 with LLVM exceptions.
