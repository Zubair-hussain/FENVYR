# "Clang" CFE Internals Manual: The Clang "Basic" Library

This library certainly needs a better name. The "basic" library contains a
number of low-level utilities for tracking and manipulating source buffers,
locations within the source buffers, diagnostics, tokens, target abstraction,
and information about the subset of the language being compiled for.

Part of this infrastructure is specific to C (such as the `TargetInfo`
class), other parts could be reused for other non-C-based languages
(`SourceLocation`, `SourceManager`, `Diagnostics`, `FileManager`).
When and if there is future demand, we can figure out if it makes sense to
introduce a new library, move the general classes somewhere else, or introduce
some other solution.

We describe the roles of these classes in order of their dependencies.

### The Diagnostics Subsystem

The Clang Diagnostics subsystem is an important part of how the compiler
communicates with the human. Diagnostics are the warnings and errors produced
when the code is incorrect or dubious. In Clang, each diagnostic produced has
(at the minimum) a unique ID, an English translation associated with it, a
`SourceLocation` to "put the caret", and a severity
(e.g., `WARNING` or `ERROR`). They can also optionally include a number of
arguments to the diagnostic (which fill in "%0"'s in the string) as well as a
number of source ranges that are related to the diagnostic.

In this section, we'll be giving examples produced by the Clang command line
driver, but diagnostics can be `rendered in many different ways` depending on how the `DiagnosticConsumer` interface is
implemented. A representative example of a diagnostic is:

```text
t.c:38:15: error: invalid operands to binary expression ('int *' and '_Complex float')
P = (P-42) + Gamma*4;
    ~~~~~~ ^ ~~~~~~~
```

In this example, you can see the English translation, the severity (error), you
can see the source location (the caret ("`^`") and file/line/column info),
the source ranges "`~~~~`", arguments to the diagnostic ("`int*`" and
"`_Complex float`"). You'll have to believe me that there is a unique ID
backing the diagnostic :).

Getting all of this to happen has several steps and involves many moving
pieces, this section describes them and talks about best practices when adding
a new diagnostic.

#### The `Diagnostic*Kinds.td` files

Diagnostics are created by adding an entry to one of the
`clang/Basic/Diagnostic*Kinds.td` files, depending on what library will be
using it. From this file, `tblgen` generates the unique ID of the
diagnostic, the severity of the diagnostic and the English translation + format
string.

There is little sanity with the naming of the unique ID's right now. Some
start with `err_`, `warn_`, `ext_` to encode the severity into the name.
Since the enum is referenced in the C++ code that produces the diagnostic, it
is somewhat useful for it to be reasonably short.

The severity of the diagnostic comes from the set {`NOTE`, `REMARK`,
`WARNING`,
`EXTENSION`, `EXTWARN`, `ERROR`}. The `ERROR` severity is used for
diagnostics indicating the program is never acceptable under any circumstances.
When an error is emitted, the AST for the input code may not be fully built.
The `EXTENSION` and `EXTWARN` severities are used for extensions to the
language that Clang accepts. This means that Clang fully understands and can
represent them in the AST, but we produce diagnostics to tell the user their
code is non-portable. The difference is that the former are ignored by
default, and the latter warn by default. The `WARNING` severity is used for
constructs that are valid in the currently selected source language but that
are dubious in some way. The `REMARK` severity provides generic information
about the compilation that is not necessarily related to any dubious code. The
`NOTE` level is used to staple more information onto previous diagnostics.

These *severities* are mapped into a smaller set (the `Diagnostic::Level`
enum, {`Ignored`, `Note`, `Remark`, `Warning`, `Error`, `Fatal`}) of
output
*levels* by the diagnostics subsystem based on various configuration options.
Clang internally supports a fully fine-grained mapping mechanism that allows
you to map almost any diagnostic to the output level that you want. The only
diagnostics that cannot be mapped are `NOTE`s, which always follow the
severity of the previously emitted diagnostic and `ERROR`s, which can only
be mapped to `Fatal` (it is not possible to turn an error into a warning, for
example).

Diagnostic mappings are used in many ways. For example, if the user specifies
`-pedantic`, `EXTENSION` maps to `Warning`, if they specify
`-pedantic-errors`, it turns into `Error`. This is used to implement
options like `-Wunused_macros`, `-Wundef`, etc.

Mapping to `Fatal` should only be used for diagnostics that are considered so
severe that error recovery won't be able to recover sensibly from them (thus
spewing a ton of bogus errors). One example of this class of error is failure
to `#include` a file.

##### Extension vs ExtWarn

Deciding whether to use `Extension` or `ExtWarn` can be difficult.
`ExtWarn` should be used if one of the following applies (or another good reason is stated):
- the extension is likely to be used incorrectly (e.g. `-Wvla`);
- the diagnosed code is likely wrong (e.g. `-Wmain`);
- the extension is likely surprising in some cases (e.g. `SFINAEFailure`);
- the extension is deprecated (e.g. `-Wauto-storage-class`).

`Extension` should be used in all other circumstances.

#### Diagnostic Wording

The wording used for a diagnostic is critical because it is the only way for a
user to know how to correct their code. Use the following suggestions when
wording a diagnostic:

- Diagnostics in Clang do not start with a capital letter and do not end with
  punctuation.

  - This does not apply to proper nouns like `Clang` or `OpenMP`, to
    acronyms like `GCC` or `ARC`, or to language standards like `C23`
    or `C++17`.
  - A trailing question mark is allowed. e.g., `unknown identifier %0; did
    you mean %1?`.

- Appropriately capitalize proper nouns like `Clang`, `OpenCL`, `GCC`,
  `Objective-C`, etc. and language standard versions like `C11` or `C++11`.

- The wording should be succinct. If necessary, use a semicolon to combine
  sentence fragments instead of using complete sentences. e.g., prefer wording
  like `'%0' is deprecated; it will be removed in a future release of Clang`
  over wording like `'%0' is deprecated. It will be removed in a future release
  of Clang`.

- The wording should be actionable and avoid using standards terms or grammar
  productions that a new user would not be familiar with. e.g., prefer wording
  like `missing semicolon` over wording like `syntax error` (which is not
  actionable) or `expected unqualified-id` (which uses standards terminology).

- The wording should clearly explain what is wrong with the code rather than
  restating what the code does. e.g., prefer wording like `type %0 requires a
  value in the range %1 to %2` over wording like `%0 is invalid`.

- The wording should have enough contextual information to help the user
  identify the issue in a complex expression. e.g., prefer wording like
  `both sides of the %0 binary operator are identical` over wording like
  `identical operands to binary operator`.

- Use single quotes to denote syntactic constructs or command line arguments
  named in a diagnostic message. e.g., prefer wording like `'this' pointer
  cannot be null in well-defined C++ code` over wording like `this pointer
  cannot be null in well-defined C++ code`.

- Prefer diagnostic wording without contractions whenever possible. The single
  quote in a contraction can be visually distracting due to its use with
  syntactic constructs, and contractions can be harder to understand for non-
  native English speakers.

#### The Format String

The format string for the diagnostic is very simple, but it has some power. It
takes the form of a string in English with markers that indicate where and how
arguments to the diagnostic are inserted and formatted. For example, here are
some simple format strings:

```c++
"binary integer literals are an extension"
"format string contains '\\0' within the string body"
"more '%%' conversions than data arguments"
"invalid operands to binary expression (%0 and %1)"
"overloaded '%0' must be a %select{unary|binary|unary or binary}2 operator"
     " (has %1 parameter%s1)"
```

These examples show some important points of format strings. You can use any
plain ASCII character in the diagnostic string except "`%`" without a
problem, but these are C strings, so you have to use and be aware of all the C
escape sequences (as in the second example). If you want to produce a "`%`"
in the output, use the "`%%`" escape sequence, like the third diagnostic.
Finally, Clang uses the "`%...[digit]`" sequences to specify where and how
arguments to the diagnostic are formatted.

Arguments to the diagnostic are numbered according to how they are specified by
the C++ code that `produces them`, and are
referenced by `%0` .. `%9`. If you have more than 10 arguments to your
diagnostic, you are doing something wrong :). Unlike `printf`, there is no
requirement that arguments to the diagnostic end up in the output in the same
order as they are specified; you could have a format string with "`%1 %0`"
that swaps them, for example. The text in between the percent and digit are
formatting instructions. If there are no instructions, the argument is just
turned into a string and substituted in.

Here are some "best practices" for writing the English format string:

- Keep the string short. It should ideally fit in the 80-column limit of the
  `DiagnosticKinds.td` file. This avoids the diagnostic wrapping when
  printed, and forces you to think about the important point you are conveying
  with the diagnostic.
- Take advantage of location information. The user will be able to see the
  line and location of the caret, so you don't need to tell them that the
  problem is with the 4th argument to the function: just point to it.
- Do not capitalize the diagnostic string, and do not end it with a period.
- If you need to quote something in the diagnostic string, use single quotes.

Diagnostics should never take random English strings as arguments: you
shouldn't use "`you have a problem with %0`" and pass in things like "`your
argument`" or "`your return value`" as arguments. Doing this prevents
`translating` the Clang diagnostics to other
languages (because they'll get random English words in their otherwise
localized diagnostic). The exceptions to this are C/C++ language keywords
(e.g., `auto`, `const`, `mutable`, etc) and C/C++ operators (`/=`).
Note that things like "pointer" and "reference" are not keywords. On the other
hand, you *can* include anything that comes from the user's source code,
including variable names, types, labels, etc. The "`select`" format can be
used to achieve this sort of thing in a localizable way, see below.

#### Formatting a Diagnostic Argument

Arguments to diagnostics are fully typed internally and come from a couple of
different classes: integers, types, names, and random strings. Depending on
the class of the argument, it can be optionally formatted in different ways.
This gives the `DiagnosticConsumer` information about what the argument means
without requiring it to use a specific presentation (consider this MVC for
Clang :).

It is really easy to add format specifiers to the Clang diagnostics system, but
they should be discussed before they are added. If you are creating a lot of
repetitive diagnostics and/or have an idea for a useful formatter, please bring
it up on the cfe-dev mailing list.

Here are the different diagnostic argument formats currently supported by
Clang:

**"s" format**

Example:

: `"requires %0 parameter%s0"`

Class:

: Integers

Description:

: This is a simple formatter for integers that is useful when producing English
  diagnostics. When the integer is 1, it prints as nothing. When the integer
  is not 1, it prints as "`s`". This allows some simple grammatical forms to
  be to be handled correctly, and eliminates the need to use gross things like
  `"requires %1 parameter(s)"`. Note, this only handles adding a simple
  "`s`" character, it will not handle situations where pluralization is more
  complicated such as turning `fancy` into `fancies` or `mouse` into
  `mice`. You can use the "plural" format specifier to handle such situations.

**"select" format**

Example:

: `"must be a %select{unary|binary|unary or binary}0 operator"`

Class:

: Integers

Description:

: This format specifier is used to merge multiple related diagnostics together
  into one common one, without requiring the difference to be specified as an
  English string argument. Instead of specifying the string, the diagnostic
  gets an integer argument, and the format string selects the numbered option.
  In this case, the "`%0`" value must be an integer in the range [0..2]. If
  it is 0, it prints "unary", if it is 1 it prints "binary" if it is 2, it
  prints "unary or binary". This allows other language translations to
  substitute reasonable words (or entire phrases) based on the semantics of the
  diagnostic instead of having to do things textually. The selected string
  does undergo formatting.

**"enum_select" format**

Example:

: `unknown frobbling of a %enum_select<FrobbleKind>{%VarDecl{variable declaration}|%FuncDecl{function declaration}}0 when blarging`

Class:

: Integers

Description:

: This format specifier is used exactly like a `select` specifier, except it
  additionally generates a namespace, enumeration, and enumerator list based on
  the format string given. In the above case, a namespace is generated named
  `FrobbleKind` that has an unscoped enumeration with the enumerators
  `VarDecl` and `FuncDecl`, which correspond to the values 0 and 1. This
  permits a clearer use of the `Diag` in source code, as the above could be
  called as: `Diag(Loc, diag::frobble) << diag::FrobbleKind::VarDecl`.

**"plural" format**

Example:

: `"you have %0 %plural{1:mouse|:mice}0 connected to your computer"`

Class:

: Integers

Description:

: This is a formatter for complex plural forms. It is designed to handle even
  the requirements of languages with very complex plural forms, as many Baltic
  languages have. The argument consists of a series of expression/form pairs,
  separated by ":", where the first form whose expression evaluates to true is
  the result of the modifier.

  An expression can be empty, in which case it is always true. See the example
  at the top. Otherwise, it is a series of one or more numeric conditions,
  separated by ",". If any condition matches, the expression matches. Each
  numeric condition can take one of three forms.

  - number: A simple decimal number matches if the argument is the same as the
    number. Example: `"%plural{1:mouse|:mice}0"`
  - range: A range in square brackets matches if the argument is within the
    range. The range is inclusive on both ends. Example:
    `"%plural{0:none|1:one|[2,5]:some|:many}0"`
  - modulo: A modulo operator is followed by a number, and equals sign and
    either a number or a range. The tests are the same as for plain numbers
    and ranges, but the argument is taken modulo the number first. Example:
    `"%plural{%100=0:even hundred|%100=[1,50]:lower half|:everything else}1"`

  The parser is very unforgiving. A syntax error, even whitespace, will abort,
  as will a failure to match the argument against any expression.

**"ordinal" format**

Example:

: `"ambiguity in %ordinal0 argument"`

Class:

: Integers

Description:

: This is a formatter which represents the argument number as an ordinal: the
  value `1` becomes `1st`, `3` becomes `3rd`, and so on. Values less than `1`
  are not supported. This formatter is currently hard-coded to use English
  ordinals.

**"human" format**

Example:

: `"total size is %human0 bytes"`

Class:

: Integers

Description:

: This is a formatter which represents the argument number in a human-readable
  format: the value `123` stays `123`, `12345` becomes `12.34k`,
  `6666666` becomes `6.67M`, and so on for 'G' and 'T'.

**"objcclass" format**

Example:

: `"method %objcclass0 not found"`

Class:

: `DeclarationName`

Description:

: This is a simple formatter that indicates the `DeclarationName` corresponds
  to an Objective-C class method selector. As such, it prints the selector
  with a leading "`+`".

**"objcinstance" format**

Example:

: `"method %objcinstance0 not found"`

Class:

: `DeclarationName`

Description:

: This is a simple formatter that indicates the `DeclarationName` corresponds
  to an Objective-C instance method selector. As such, it prints the selector
  with a leading "`-`".

**"q" format**

Example:

: `"candidate found by name lookup is %q0"`

Class:

: `NamedDecl *` or `Expr *`

Description:

: For a `NamedDecl *`, this formatter indicates that the fully-qualified name of
  the declaration should be printed, e.g., "`std::vector`" rather than
  "`vector`". For an `Expr *`, it prints the expression with canonicalized
  types and expanded template arguments in qualified references (without
  expanding the full contents of large arrays), used for failed boolean
  requirement expressions.

**"diff" format**

Example:

: `"no known conversion %diff{from $ to $|from argument type to parameter type}1,2"`

Class:

: `QualType`

Description:

: This formatter takes two `QualType`s and attempts to print a template
  difference between the two. If tree printing is off, the text inside the
  braces before the pipe is printed, with the formatted text replacing the
  `$`. If tree printing is on, the text after the pipe is printed and a type
  tree is printed after the diagnostic message.

**"sub" format**

Example:

: Given the following record definition of type `TextSubstitution`:

  ```text
  def select_ovl_candidate : TextSubstitution<
    "%select{function|constructor}0%select{| template| %2}1">;
  ```

  which can be used as

  ```text
  def note_ovl_candidate : Note<
    "candidate %sub{select_ovl_candidate}3,2,1 not viable">;
  ```

  and will act as if it were written
  `"candidate %select{function|constructor}3%select{| template| %1}2 not viable"`.

Description:

: This format specifier is used to avoid repeating strings verbatim in multiple
  diagnostics. The argument to `%sub` must name a `TextSubstitution` tblgen
  record. The substitution must specify all arguments used by the substitution,
  and the modifier indexes in the substitution are re-numbered accordingly. The
  substituted text must itself be a valid format string before substitution.

**"quoted" format**

Example:

: `"expression %quoted0 evaluates to 0"`

Class:

: `String`

Description:

: This is a simple formatter which adds quotes around the given string.
  This is useful when the argument could be a string in some cases, but
  another class in other cases, and it needs to be quoted consistently.

#### Producing the Diagnostic

Now that you've created the diagnostic in the `Diagnostic*Kinds.td` file, you
need to write the code that detects the condition in question and emits the new
diagnostic. Various components of Clang (e.g., the preprocessor, `Sema`,
etc.) provide a helper function named "`Diag`". It creates a diagnostic and
accepts the arguments, ranges, and other information that goes along with it.

For example, the binary expression error comes from code like this:

```c++
if (various things that are bad)
  Diag(Loc, diag::err_typecheck_invalid_operands)
    << lex->getType() << rex->getType()
    << lex->getSourceRange() << rex->getSourceRange();
```

This shows the use of the `Diag` method: it takes a location (a
`SourceLocation` object) and a diagnostic enum value
(which matches the name from `Diagnostic*Kinds.td`). If the diagnostic takes
arguments, they are specified with the `<<` operator: the first argument
becomes `%0`, the second becomes `%1`, etc. The diagnostic interface
allows you to specify arguments of many different types, including `int` and
`unsigned` for integer arguments, `const char*` and `std::string` for
string arguments, `DeclarationName` and `const IdentifierInfo *` for names,
`QualType` for types, etc. `SourceRange`s are also specified with the
`<<` operator, but do not have a specific ordering requirement.

As you can see, adding and producing a diagnostic is pretty straightforward.
The hard part is deciding exactly what you need to say to help the user,
picking a suitable wording, and providing the information needed to format it
correctly. The good news is that the call site that issues a diagnostic should
be completely independent of how the diagnostic is formatted and in what
language it is rendered.

#### Fix-It Hints

In some cases, the front end emits diagnostics when it is clear that some small
change to the source code would fix the problem. For example, a missing
semicolon at the end of a statement or a use of deprecated syntax that is
easily rewritten into a more modern form. Clang tries very hard to emit the
diagnostic and recover gracefully in these and other cases.

However, for these cases where the fix is obvious, the diagnostic can be
annotated with a hint (referred to as a "fix-it hint") that describes how to
change the code referenced by the diagnostic to fix the problem. For example,
it might add the missing semicolon at the end of the statement or rewrite the
use of a deprecated construct into something more palatable. Here is one such
example from the C++ front end, where we warn about the right-shift operator
changing meaning from C++98 to C++11:

```text
test.cpp:3:7: warning: use of right-shift operator ('>>') in template argument
                       will require parentheses in C++11
A<100 >> 2> *a;
      ^
  (       )
```

Here, the fix-it hint is suggesting that parentheses be added, and showing
exactly where those parentheses would be inserted into the source code. The
fix-it hints themselves describe what changes to make to the source code in an
abstract manner, which the text diagnostic printer renders as a line of
"insertions" below the caret line. `Other diagnostic clients` might choose to render the code differently (e.g., as
markup inline) or even give the user the ability to automatically fix the
problem.

Fix-it hints on errors and warnings need to obey these rules:

- Since they are automatically applied if `-Xclang -fixit` is passed to the
  driver, they should only be used when it's very likely they match the user's
  intent.
- Clang must recover from errors as if the fix-it had been applied.
- Fix-it hints on a warning must not change the meaning of the code.
  However, a hint may clarify the meaning as intentional, for example by adding
  parentheses when the precedence of operators isn't obvious.

If a fix-it can't obey these rules, put the fix-it on a note. Fix-its on notes
are not applied automatically.

All fix-it hints are described by the `FixItHint` class, instances of which
should be attached to the diagnostic using the `<<` operator in the same way
that highlighted source ranges and arguments are passed to the diagnostic.
Fix-it hints can be created with one of three constructors:

- `FixItHint::CreateInsertion(Loc, Code)`

  Specifies that the given `Code` (a string) should be inserted before the
  source location `Loc`.

- `FixItHint::CreateRemoval(Range)`

  Specifies that the code in the given source `Range` should be removed.

- `FixItHint::CreateReplacement(Range, Code)`

  Specifies that the code in the given source `Range` should be removed,
  and replaced with the given `Code` string.

#### The `DiagnosticConsumer` Interface

Once code generates a diagnostic with all of the arguments and the rest of the
relevant information, Clang needs to know what to do with it. As previously
mentioned, the diagnostic machinery goes through some filtering to map a
severity onto a diagnostic level, then (assuming the diagnostic is not mapped
to "`Ignore`") it invokes an object that implements the `DiagnosticConsumer`
interface with the information.

It is possible to implement this interface in many different ways. For
example, the normal Clang `DiagnosticConsumer` (named
`TextDiagnosticPrinter`) turns the arguments into strings (according to the
various formatting rules), prints out the file/line/column information and the
string, then prints out the line of code, the source ranges, and the caret.
However, this behavior isn't required.

Another implementation of the `DiagnosticConsumer` interface is the
`TextDiagnosticBuffer` class, which is used when Clang is in `-verify`
mode. Instead of formatting and printing out the diagnostics, this
implementation just captures and remembers the diagnostics as they fly by.
Then `-verify` compares the list of produced diagnostics to the list of
expected ones. If they disagree, it prints out its own output. Full
documentation for the `-verify` mode can be found at
`verifying-diagnostics`.

There are many other possible implementations of this interface, and this is
why we prefer diagnostics to pass down rich structured information in
arguments. For example, an HTML output might want declaration names to be
linkified to where they come from in the source. Another example is that a GUI
might let you click on typedefs to expand them. This application would want to
pass significantly more information about types through to the GUI than a
simple flat string. The interface allows this to happen.

#### Adding Translations to Clang

Not possible yet! Diagnostic strings should be written in UTF-8, the client can
translate to the relevant code page if needed. Each translation completely
replaces the format string for the diagnostic.

### The `SourceLocation` and `SourceManager` classes

Strangely enough, the `SourceLocation` class represents a location within the
source code of the program. Important design points include:

1. `sizeof(SourceLocation)` must be extremely small, as these are embedded
   into many AST nodes and are passed around often. Currently, it is 32 bits.
2. `SourceLocation` must be a simple value object that can be efficiently
   copied.
3. We should be able to represent a source location for any byte of any input
   file. This includes in the middle of tokens, in whitespace, in trigraphs,
   etc.
4. A `SourceLocation` must encode the current `#include` stack that was
   active when the location was processed. For example, if the location
   corresponds to a token, it should contain the set of `#include`s active
   when the token was lexed. This allows us to print the `#include` stack
   for a diagnostic.
5. `SourceLocation` must be able to describe macro expansions, capturing both
   the ultimate instantiation point and the source of the original character
   data.

In practice, the `SourceLocation` works together with the `SourceManager`
class to encode two pieces of information about a location: its spelling
location and its expansion location. For most tokens, these will be the
same. However, for a macro expansion (or tokens that came from a `_Pragma`
directive), these will describe the location of the characters corresponding to
the token and the location where the token was used (i.e., the macro
expansion point or the location of the `_Pragma` itself).

The Clang front-end inherently depends on the location of a token being tracked
correctly. If it is ever incorrect, the front-end may get confused and die.
The reason for this is that the notion of the "spelling" of a `Token` in
Clang depends on being able to find the original input characters for the
token. This concept maps directly to the "spelling location" for the token.

### `SourceRange` and `CharSourceRange`

% mostly taken from https://discourse.llvm.org/t/code-ranges-of-tokens-ast-elements/16893/2

Clang represents most source ranges by [first, last], where "first" and "last"
each point to the beginning of their respective tokens. For example, consider
the `SourceRange` of the following statement:

```text
x = foo + bar;
^first    ^last
```

To map from this representation to a character-based representation, the "last"
location needs to be adjusted to point to (or past) the end of that token with
either `Lexer::MeasureTokenLength()` or `Lexer::getLocForEndOfToken()`. For
the rare cases where character-level source ranges information is needed, we use
the `CharSourceRange` class.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/InternalsManual.html. Licence: Apache-2.0 with LLVM exceptions.
