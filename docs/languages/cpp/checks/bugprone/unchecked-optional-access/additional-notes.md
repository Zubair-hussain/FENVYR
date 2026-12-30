# bugprone-unchecked-optional-access: Additional notes

### Aliases created via `using` declarations

The check is aware of aliases of optional types that are created via
`using` declarations. For example:

```c++
using OptionalInt = std::optional<int>;

void f(OptionalInt opt) {
  use(opt.value()); // unsafe: it is unclear whether `opt` has a value.
}
```

### Lambdas

The check does not currently report unsafe optional accesses in lambdas.
A future version will expand the scope to lambdas, following the rules
outlined above. It is best to follow the same principles when using
optionals in lambdas.

### Access with `operator*()` vs. `value()`

Given that `value()` has well-defined behavior (either throwing an exception
or terminating the program), why treat it the same as `operator*()` which
causes undefined behavior (UB)? That is, why is it considered unsafe to access
an optional with `value()`, if it's not provably populated with a value? For
that matter, why is `CHECK()` followed by `operator*()` any better than
`value()`, given that they are semantically equivalent (on configurations
that disable exceptions)?

The answer is that we assume most users do not realize the difference between
`value()` and `operator*()`. Shifting to `operator*()` and some form of
explicit value-presence check or explicit program termination has two
advantages:

- Readability. The check, and any potential side effects like program
  shutdown, are very clear in the code. Separating access from checks can
  actually make the checks more obvious.
- Performance. A single check can cover many or even all accesses within
  scope. This gives the user the best of both worlds -- the safety of a
  dynamic check, but without incurring redundant costs.

### GoogleTest awareness

The check recognizes common macros like `ASSERT_TRUE` and `ASSERT_FALSE`:

```c++
TEST(OptionalTest, CheckValue) {
  std::optional<int> opt;
  EXPECT_TRUE(opt.has_value());
  EXPECT_EQ(opt.value(), 42); // unsafe: EXPECT_TRUE doesn't terminate test.

  ASSERT_TRUE(opt.has_value());
  EXPECT_EQ(opt.value(), 42); // safe: ASSERT_TRUE terminates if no value.
}
```

Less common macros such as `ASSERT_NE(..., nullopt)` and `ASSERT_THAT` are
not currently supported and are ignored, which may result in false positives.

### Options

**`IgnoreSmartPointerDereference`**

If set to `true`, the check ignores optionals that
are reached through overloaded smart-pointer-like dereference (`operator*`,
`operator->`) on classes other than the optional type itself. This helps
avoid false positives where the analysis cannot equate results across such
calls. This does not cover access through `operator[]`. Default is `false`.

**`IgnoreValueCalls`**

If set to `true`, the check does not diagnose calls
to `optional::value()`. Diagnostics for `operator*()` and
`operator->()` remain enabled. This is useful for codebases that
intentionally rely on `value()` for defined, guarded access while still
flagging UB-prone operator dereferences. Default is `false`.

**`BoolSolverModel`**

Can be set to `SAT` or `Simple`. The flow-sensitive analysis uses Boolean
formulas to model whether an `optional<T>` object has a value among other
conditions. The analysis checks that, during accesses, the "has a value" state
is provably true. The `SAT` model uses a SAT solver for this proof, so it can
handle `branches with correlated conditions` and
branches that contain ORs. The `Simple` model does a more limited tracking of
Boolean constants, and evaluates formulas without backtracking given assumptions
at branch points, and does not introduce ORs for joins. As a result, the
`Simple` model is faster but may have more false positives. Default is `SAT`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/unchecked-optional-access.html. Licence: Apache-2.0 with LLVM exceptions.
