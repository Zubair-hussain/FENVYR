# Clang Transformer Tutorial: Reference: ranges, stencils, edits, rules

The above examples demonstrate just the basics of rewrite rules. Every element
we touched on has more available constructors: range selectors, stencils, edits
and rules. In this section, we'll briefly review each in turn, with references
to the source headers for up-to-date information. First, though, we clarify what
rewrite rules are actually rewriting.

### Rewriting ASTs to... Text?

The astute reader may have noticed that we've been somewhat vague in our
explanation of what the rewrite rules are actually rewriting. We've referred to
"code", but code can be represented both as raw source text and as an abstract
syntax tree. So, which one is it?

Ideally, we'd be rewriting the input AST to a new AST, but clang's AST is not
terribly amenable to this kind of transformation. So, we compromise: we express
our patterns and the names that they bind in terms of the AST, but our changes
in terms of source code text. We've designed Transformer's language to bridge
the gap between the two representations, in an attempt to minimize the user's
need to reason about source code locations and other, low-level syntactic
details.

### Range Selectors

Transformer provides a small API for describing source ranges: the
`RangeSelector` combinators. These ranges are most commonly used to specify the
source code affected by an edit and to extract source code in constructing new
text.

Roughly, there are two kinds of range combinators: ones that select a source
range based on the AST, and others that combine existing ranges into new ranges.
For example, `node` selects the range of source spanned by a particular AST
node, as we've seen, while `after` selects the (empty) range located immediately
after its argument range. So, `after(node("id"))` is the empty range immediately
following the AST node bound to `id`.

For the full collection of `RangeSelector`s, see the header,
[clang/Tooling/Transformer/RangeSelector.h](https://github.com/llvm/llvm-project/blob/main/clang/include/clang/Tooling/Transformer/RangeSelector.h)

### Stencils

Transformer offers a large and growing collection of combinators for
constructing output. Above, we demonstrated `cat`, the core function for
constructing stencils. It takes a series of arguments, of three possible kinds:

1. Raw text, to be copied directly to the output.
2. Selector: specified with a `RangeSelector`, indicates a range of source text
   to copy to the output.
3. Builder: an operation that constructs a code snippet from its arguments. For
   example, the `access` function we saw above.

Data of these different types are all represented (generically) by a `Stencil`.
`cat` takes text and `RangeSelector`s directly as arguments, rather than
requiring that they be constructed with a builder; other builders are
constructed explicitly.

In general, `Stencil`s produce text from a match result. So, they are not
limited to generating source code, but can also be used to generate diagnostic
messages that reference (named) elements of the matched code, like we saw in the
example of rewriting method calls.

Further details of the `Stencil` type are documented in the header file
[clang/Tooling/Transformer/Stencil.h](https://github.com/llvm/llvm-project/blob/main/clang/include/clang/Tooling/Transformer/Stencil.h).

### Edits

Transformer supports additional forms of edits. First, in a `changeTo`, we can
specify the particular portion of code to be replaced, using the same
`RangeSelector` we saw earlier. For example, we could change the function name
in a function declaration with:

```c++
makeRule(functionDecl(hasName("bad")).bind(f),
         changeTo(name(f), cat("good")),
         cat("bad is now good"));
```

We also provide simpler editing primitives for insertion and deletion:
`insertBefore`, `insertAfter` and `remove`. These can all be found in the header
file
[clang/Tooling/Transformer/RewriteRule.h](https://github.com/llvm/llvm-project/blob/main/clang/include/clang/Tooling/Transformer/RewriteRule.h).

We are not limited one edit per match found. Some situations require making
multiple edits for each match. For example, suppose we wanted to swap two
arguments of a function call.

For this, we provide an overload of `makeRule` that takes a list of edits,
rather than just a single one. Our example might look like:

```c++
makeRule(callExpr(...),
        {changeTo(node(arg0), cat(node(arg2))),
         changeTo(node(arg2), cat(node(arg0)))},
        cat("swap the first and third arguments of the call"));
```

### `EditGenerator`s (Advanced)

The particular edits we've seen so far are all instances of the `ASTEdit` class,
or a list of such. But, not all edits can be expressed as `ASTEdit`s. So, we
also support a very general signature for edit generators:

```c++
using EditGenerator = MatchConsumer<llvm::SmallVector<Edit, 1>>;
```

That is, an `EditGenerator` is function that maps a `MatchResult` to a set
of edits, or fails. This signature supports a very general form of computation
over match results. Transformer provides a number of functions for working with
`EditGenerator`s, most notably
[flatten](https://github.com/llvm/llvm-project/blob/1fabe6e51917bcd7a1242294069c682fe6dffa45/clang/include/clang/Tooling/Transformer/RewriteRule.h#L165-L167)
`EditGenerator`s, like list flattening. For the full list, see the header file
[clang/Tooling/Transformer/RewriteRule.h](https://github.com/llvm/llvm-project/blob/main/clang/include/clang/Tooling/Transformer/RewriteRule.h).

### Rules

We can also compose multiple *rules*, rather than just edits within a rule,
using `applyFirst`: it composes a list of rules as an ordered choice, where
Transformer applies the first rule whose pattern matches, ignoring others in the
list that follow. If the matchers are independent then order doesn't matter. In
that case, `applyFirst` is simply joining the set of rules into one.

The benefit of `applyFirst` is that, for some problems, it allows the user to
more concisely formulate later rules in the list, since their patterns need not
explicitly exclude the earlier patterns of the list. For example, consider a set
of rules that rewrite compound statements, where one rule handles the case of an
empty compound statement and the other handles non-empty compound statements.
With `applyFirst`, these rules can be expressed compactly as:

```c++
applyFirst({
  makeRule(compoundStmt(statementCountIs(0)).bind("empty"), ...),
  makeRule(compoundStmt().bind("non-empty"),...)
})
```

The second rule does not need to explicitly specify that the compound statement
is non-empty -- it follows from the rules position in `applyFirst`. For more
complicated examples, this can lead to substantially more readable code.

Sometimes, a modification to the code might require the inclusion of a
particular header file. To this end, users can modify rules to specify include
directives with `addInclude`.

For additional documentation on these functions, see the header file
[clang/Tooling/Transformer/RewriteRule.h](https://github.com/llvm/llvm-project/blob/main/clang/include/clang/Tooling/Transformer/RewriteRule.h).

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangTransformerTutorial.html. Licence: Apache-2.0 with LLVM exceptions.
