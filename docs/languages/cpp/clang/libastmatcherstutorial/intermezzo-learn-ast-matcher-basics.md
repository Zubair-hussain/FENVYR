# Tutorial for building tools using LibTooling and LibASTMatchers: Intermezzo: Learn AST matcher basics

Clang recently introduced the `ASTMatcher
library` to provide a simple, powerful, and
concise way to describe specific patterns in the AST. Implemented as a
DSL powered by macros and templates (see
[ASTMatchers.h](https://clang.llvm.org/doxygen/ASTMatchers_8h_source.html) if you're
curious), matchers offer the feel of algebraic data types common to
functional programming languages.

For example, suppose you wanted to examine only binary operators. There
is a matcher to do exactly that, conveniently named `binaryOperator`.
I'll give you one guess what this matcher does:

```c++
binaryOperator(hasOperatorName("+"), hasLHS(integerLiteral(equals(0))))
```

Shockingly, it will match against addition expressions whose left hand
side is exactly the literal 0. It will not match against other forms of
0, such as `'\0'` or `NULL`, but it will match against macros that
expand to 0. The matcher will also not match against calls to the
overloaded operator `'+'`, as there is a separate `operatorCallExpr`
matcher to handle overloaded operators.

There are AST matchers to match all the different nodes of the AST,
narrowing matchers to only match AST nodes fulfilling specific criteria,
and traversal matchers to get from one kind of AST node to another. For
a complete list of AST matchers, take a look at the [AST Matcher
References](LibASTMatchersReference.html)

All matchers that are nouns describe entities in the AST and can be
bound, so that they can be referred to whenever a match is found. To do
so, simply call the method `bind` on these matchers, e.g.:

```c++
variable(hasType(isInteger())).bind("intvar")
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LibASTMatchersTutorial.html. Licence: Apache-2.0 with LLVM exceptions.
