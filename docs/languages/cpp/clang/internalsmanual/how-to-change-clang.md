# "Clang" CFE Internals Manual: How to change Clang

### How to add an attribute

Attributes are a form of metadata that can be attached to a program construct,
allowing the programmer to pass semantic information along to the compiler for
various uses. For example, attributes may be used to alter the code generation
for a program construct, or to provide extra semantic information for static
analysis. This document explains how to add a custom attribute to Clang.
Documentation on existing attributes can be found [here](AttributeReference.md).

#### Attribute Basics

Attributes in Clang are handled in three stages: parsing into a parsed attribute
representation, conversion from a parsed attribute into a semantic attribute,
and then the semantic handling of the attribute.

Parsing of the attribute is determined by the various syntactic forms attributes
can take, such as GNU, C++11, and Microsoft style attributes, as well as other
information provided by the table definition of the attribute. Ultimately, the
parsed representation of an attribute object is a `ParsedAttr` object.
These parsed attributes chain together as a list of parsed attributes attached
to a declarator or declaration specifier. The parsing of attributes is handled
automatically by Clang, except for attributes spelled as so-called “custom”
keywords. When implementing a custom keyword attribute, the parsing of the
keyword and creation of the `ParsedAttr` object must be done manually.

Eventually, `Sema::ProcessDeclAttributeList()` is called with a `Decl` and
a `ParsedAttr`, at which point the parsed attribute can be transformed
into a semantic attribute. The process by which a parsed attribute is converted
into a semantic attribute depends on the attribute definition and semantic
requirements of the attribute. The end result, however, is that the semantic
attribute object is attached to the `Decl` object, and can be obtained by a
call to `Decl::getAttr<T>()`. Similarly, for statement attributes,
`Sema::ProcessStmtAttributes()` is called with a `Stmt` a list of
`ParsedAttr` objects to be converted into a semantic attribute.

The structure of the semantic attribute is also governed by the attribute
definition given in Attr.td. This definition is used to automatically generate
functionality used for the implementation of the attribute, such as a class
derived from `clang::Attr`, information for the parser to use, automated
semantic checking for some attributes, etc.

#### `include/clang/Basic/Attr.td`

The first step to adding a new attribute to Clang is to add its definition to
[include/clang/Basic/Attr.td](https://github.com/llvm/llvm-project/blob/main/clang/include/clang/Basic/Attr.td).
This tablegen definition must derive from the `Attr` (tablegen, not
semantic) type, or one of its derivatives. Most attributes will derive from the
`InheritableAttr` type, which specifies that the attribute can be inherited by
later redeclarations of the `Decl` it is associated with.
`InheritableParamAttr` is similar to `InheritableAttr`, except that the
attribute is written on a parameter instead of a declaration. If the attribute
applies to statements, it should inherit from `StmtAttr`. If the attribute is
intended to apply to a type instead of a declaration, such an attribute should
derive from `TypeAttr`, and will generally not be given an AST representation.
(Note that this document does not cover the creation of type attributes.) An
attribute that inherits from `IgnoredAttr` is parsed, but will generate an
ignored attribute diagnostic when used, which may be useful when an attribute is
supported by another vendor but not supported by clang.

The definition will specify several key pieces of information, such as the
semantic name of the attribute, the spellings the attribute supports, the
arguments the attribute expects, and more. Most members of the `Attr` tablegen
type do not require definitions in the derived definition as the default
suffice. However, every attribute must specify at least a spelling list, a
subject list, and a documentation list.

##### Spellings

All attributes are required to specify a spelling list that denotes the ways in
which the attribute can be spelled. For instance, a single semantic attribute
may have a keyword spelling, as well as a C++11 spelling and a GNU spelling. An
empty spelling list is also permissible and may be useful for attributes which
are created implicitly. The following spellings are accepted:

The C++ standard specifies that “any [non-standard attribute] that is not
recognized by the implementation is ignored” (`[dcl.attr.grammar]`).
The rule for C is similar. This makes `CXX11` and `C23` spellings
unsuitable for attributes that affect the type system, that change the
binary interface of the code, or that have other similar semantic meaning.

`RegularKeyword` provides an alternative way of spelling such attributes.
It reuses the production rules for standard attributes, but it applies them
to plain keywords rather than to `[[…]]` sequences. Compilers that don't
recognize the keyword are likely to report an error of some kind.

For example, the `ArmStreaming` function type attribute affects
both the type system and the binary interface of the function.
It cannot therefore be spelled `[[arm::streaming]]`, since compilers
that don't understand `arm::streaming` would ignore it and miscompile
the code. `ArmStreaming` is instead spelled `__arm_streaming`, but it
can appear wherever a hypothetical `[[arm::streaming]]` could appear.

##### Subjects

Attributes appertain to one or more subjects. If the attribute attempts to
attach to a subject that is not in the subject list, a diagnostic is issued
automatically. Whether the diagnostic is a warning or an error depends on how
the attribute's `SubjectList` is defined, but the default behavior is to warn.
The diagnostics displayed to the user are automatically determined based on the
subjects in the list, but a custom diagnostic parameter can also be specified in
the `SubjectList`. The diagnostics generated for subject list violations are
calculated automatically or specified by the subject list itself. If a
previously unused Decl node is added to the `SubjectList`, the logic used to
automatically determine the diagnostic parameter in [utils/TableGen/ClangAttrEmitter.cpp](https://github.com/llvm/llvm-project/blob/main/clang/utils/TableGen/ClangAttrEmitter.cpp)
may need to be updated.

By default, all subjects in the SubjectList must either be a Decl node defined
in `DeclNodes.td`, or a statement node defined in `StmtNodes.td`. However,
more complex subjects can be created by creating a `SubsetSubject` object.
Each such object has a base subject which it appertains to (which must be a
Decl or Stmt node, and not a SubsetSubject node), and some custom code which is
called when determining whether an attribute appertains to the subject. For
instance, a `NonBitField` SubsetSubject appertains to a `FieldDecl`, and
tests whether the given FieldDecl is a bit field. When a SubsetSubject is
specified in a SubjectList, a custom diagnostic parameter must also be provided.

Diagnostic checking for attribute subject lists for declaration and statement
attributes is automated except when `HasCustomParsing` is set to `1`.

##### Documentation

All attributes must have some form of documentation associated with them.
Documentation is table generated on the public web server by a server-side
process that runs daily. Generally, the documentation for an attribute is a
stand-alone definition in [include/clang/Basic/AttrDocs.td](https://github.com/llvm/llvm-project/blob/main/clang/include/clang/Basic/AttrDocs.td)
that is named after the attribute being documented.

If the attribute is not for public consumption, or is an implicitly-created
attribute that has no visible spelling, the documentation list can specify the
`InternalOnly` object. Otherwise, the attribute should have its documentation
added to AttrDocs.td.

Documentation derives from the `Documentation` tablegen type. All derived
types must specify a documentation category and the actual documentation itself.
Additionally, it can specify a custom heading for the attribute, though a
default heading will be chosen when possible.

There are four predefined documentation categories: `DocCatFunction` for
attributes that appertain to function-like subjects, `DocCatVariable` for
attributes that appertain to variable-like subjects, `DocCatType` for type
attributes, and `DocCatStmt` for statement attributes. A custom documentation
category should be used for groups of attributes with similar functionality.
Custom categories are good for providing overview information for the attributes
grouped under it. For instance, the consumed annotation attributes define a
custom category, `DocCatConsumed`, that explains what consumed annotations are
at a high level.

Documentation content (whether it is for an attribute or a category) is written
using Markdown (MyST) syntax.

After writing the documentation for the attribute, it should be locally tested
to ensure that there are no issues generating the documentation on the server.
Local testing requires a fresh build of clang-tblgen. To generate the attribute
documentation, execute the following command:

```
clang-tblgen -gen-attr-docs -I /path/to/clang/include /path/to/clang/include/clang/Basic/Attr.td -o /path/to/clang/docs/AttributeReference.md
```

When testing locally, *do not* commit changes to `AttributeReference.md`.
This file is generated by the server automatically, and any changes made to this
file will be overwritten.

##### Arguments

Attributes may optionally specify a list of arguments that can be passed to the
attribute. Attribute arguments specify both the parsed form and the semantic
form of the attribute. For example, if `Args` is
`[StringArgument<"Arg1">, IntArgument<"Arg2">]` then
`__attribute__((myattribute("Hello", 3)))` will be a valid use; it requires
two arguments while parsing, and the Attr subclass' constructor for the
semantic attribute will require a string and integer argument.

All arguments have a name and a flag that specifies whether the argument is
optional. The associated C++ type of the argument is determined by the argument
definition type. If the existing argument types are insufficient, new types can
be created, but it requires modifying [utils/TableGen/ClangAttrEmitter.cpp](https://github.com/llvm/llvm-project/blob/main/clang/utils/TableGen/ClangAttrEmitter.cpp)
to properly support the type.

##### Other Properties

The `Attr` definition has other members which control the behavior of the
attribute. Many of them are special-purpose and beyond the scope of this
document, however a few deserve mention.

If the parsed form of the attribute is more complex, or differs from the
semantic form, the `HasCustomParsing` bit can be set to `1` for the class,
and the parsing code in [Parser::ParseGNUAttributeArgs()](https://github.com/llvm/llvm-project/blob/main/clang/lib/Parse/ParseDecl.cpp)
can be updated for the special case. Note that this only applies to arguments
with a GNU spelling -- attributes with a \_\_declspec spelling currently ignore
this flag and are handled by `Parser::ParseMicrosoftDeclSpec`.

Note that setting this member to 1 will opt out of common attribute semantic
handling, requiring extra implementation efforts to ensure the attribute
appertains to the appropriate subject, etc.

If the attribute should not be propagated from a template declaration to an
instantiation of the template, set the `Clone` member to 0. By default, all
attributes will be cloned to template instantiations.

Attributes that do not require an AST node should set the `ASTNode` field to
`0` to avoid polluting the AST. Note that anything inheriting from
`TypeAttr` or `IgnoredAttr` automatically do not generate an AST node. All
other attributes generate an AST node by default. The AST node is the semantic
representation of the attribute.

The `LangOpts` field specifies a list of language options required by the
attribute. For instance, all of the CUDA-specific attributes specify `[CUDA]`
for the `LangOpts` field, and when the CUDA language option is not enabled, an
"attribute ignored" warning diagnostic is emitted. Since language options are
not table generated nodes, new language options must be created manually and
should specify the spelling used by `LangOptions` class.

Custom accessors can be generated for an attribute based on the spelling list
for that attribute. For instance, if an attribute has two different spellings:
'Foo' and 'Bar', accessors can be created:
`[Accessor<"isFoo", [GNU<"Foo">]>, Accessor<"isBar", [GNU<"Bar">]>]`
These accessors will be generated on the semantic form of the attribute,
accepting no arguments and returning a `bool`.

Attributes that do not require custom semantic handling should set the
`SemaHandler` field to `0`. Note that anything inheriting from
`IgnoredAttr` automatically do not get a semantic handler. All other
attributes are assumed to use a semantic handler by default. Attributes
without a semantic handler are not given a parsed attribute `Kind` enumerator.

"Simple" attributes, that require no custom semantic processing aside from what
is automatically provided, should set the `SimpleHandler` field to `1`.

Target-specific attributes may share a spelling with other attributes in
different targets. For instance, the ARM and MSP430 targets both have an
attribute spelled `GNU<"interrupt">`, but with different parsing and semantic
requirements. To support this feature, an attribute inheriting from
`TargetSpecificAttribute` may specify a `ParseKind` field. This field
should be the same value between all arguments sharing a spelling, and
corresponds to the parsed attribute's `Kind` enumerator. This allows
attributes to share a parsed attribute kind, but have distinct semantic
attribute classes. For instance, `ParsedAttr` is the shared
parsed attribute kind, but ARMInterruptAttr and MSP430InterruptAttr are the
semantic attributes generated.

By default, attribute arguments are parsed in an evaluated context. If the
arguments for an attribute should be parsed in an unevaluated context (akin to
the way the argument to a `sizeof` expression is parsed), set
`ParseArgumentsAsUnevaluated` to `1`.

If additional functionality is desired for the semantic form of the attribute,
the `AdditionalMembers` field specifies code to be copied verbatim into the
semantic attribute class object, with `public` access.

If two or more attributes cannot be used in combination on the same declaration
or statement, a `MutualExclusions` definition can be supplied to automatically
generate diagnostic code. This will disallow the attribute combinations
regardless of spellings used. Additionally, it will diagnose combinations within
the same attribute list, different attribute list, and redeclarations, as
appropriate.

#### Boilerplate

All semantic processing of declaration attributes happens in [lib/Sema/SemaDeclAttr.cpp](https://github.com/llvm/llvm-project/blob/main/clang/lib/Sema/SemaDeclAttr.cpp),
and generally starts in the `ProcessDeclAttribute()` function. If the
attribute has the `SimpleHandler` field set to `1` then the function to
process the attribute will be automatically generated, and nothing needs to be
done here. Otherwise, write a new `handleYourAttr()` function, and add that to
the switch statement. Please do not implement handling logic directly in the
`case` for the attribute.

Unless otherwise specified by the attribute definition, common semantic checking
of the parsed attribute is handled automatically. This includes diagnosing
parsed attributes that do not appertain to the given `Decl` or `Stmt`,
ensuring the correct minimum number of arguments are passed, etc.

If the attribute adds additional warnings, define a `DiagGroup` in
[include/clang/Basic/DiagnosticGroups.td](https://github.com/llvm/llvm-project/blob/main/clang/include/clang/Basic/DiagnosticGroups.td)
named after the attribute's `Spelling` with "\_"s replaced by "-"s. If there
is only a single diagnostic, it is permissible to use `InGroup<DiagGroup<"your-attribute">>`
directly in [DiagnosticSemaKinds.td](https://github.com/llvm/llvm-project/blob/main/clang/include/clang/Basic/DiagnosticSemaKinds.td)

All semantic diagnostics generated for your attribute, including automatically-
generated ones (such as subjects and argument counts), should have a
corresponding test case.

#### Semantic handling

Most attributes are implemented to have some effect on the compiler. For
instance, to modify the way code is generated, or to add extra semantic checks
for an analysis pass, etc. Having added the attribute definition and conversion
to the semantic representation for the attribute, what remains is to implement
the custom logic requiring use of the attribute.

The `clang::Decl` object can be queried for the presence or absence of an
attribute using `hasAttr<T>()`. To obtain a pointer to the semantic
representation of the attribute, `getAttr<T>` may be used.

The `clang::AttributedStmt` object can be queried for the presence or absence
of an attribute by calling `getAttrs()` and looping over the list of
attributes.

### How to add an expression or statement

Expressions and statements are one of the most fundamental constructs within a
compiler, because they interact with many different parts of the AST, semantic
analysis, and IR generation. Therefore, adding a new expression or statement
kind into Clang requires some care. The following list details the various
places in Clang where an expression or statement needs to be introduced, along
with patterns to follow to ensure that the new expression or statement works
well across all of the C languages. We focus on expressions, but statements
are similar.

1. Introduce parsing actions into the parser. Recursive-descent parsing is
   mostly self-explanatory, but there are a few things that are worth keeping
   in mind:

   - Keep as much source location information as possible! You'll want it later
     to produce great diagnostics and support Clang's various features that map
     between source code and the AST.
   - Write tests for all of the "bad" parsing cases, to make sure your recovery
     is good. If you have matched delimiters (e.g., parentheses, square
     brackets, etc.), use `Parser::BalancedDelimiterTracker` to give nice
     diagnostics when things go wrong.

2. Introduce semantic analysis actions into `Sema`. Semantic analysis should
   always involve two functions: an `ActOnXXX` function that will be called
   directly from the parser, and a `BuildXXX` function that performs the
   actual semantic analysis and will (eventually!) build the AST node. It's
   fairly common for the `ActOnXXX` function to do very little (often just
   some minor translation from the parser's representation to `Sema`'s
   representation of the same thing), but the separation is still important:
   C++ template instantiation, for example, should always call the `BuildXXX`
   variant. Several notes on semantic analysis before we get into construction
   of the AST:

   - Your expression probably involves some types and some subexpressions.
     Make sure to fully check that those types, and the types of those
     subexpressions, meet your expectations. Add implicit conversions where
     necessary to make sure that all of the types line up exactly the way you
     want them. Write extensive tests to check that you're getting good
     diagnostics for mistakes and that you can use various forms of
     subexpressions with your expression.
   - When type-checking a type or subexpression, make sure to first check
     whether the type is "dependent" (`Type::isDependentType()`) or whether a
     subexpression is type-dependent (`Expr::isTypeDependent()`). If any of
     these return `true`, then you're inside a template and you can't do much
     type-checking now. That's normal, and your AST node (when you get there)
     will have to deal with this case. At this point, you can write tests that
     use your expression within templates, but don't try to instantiate the
     templates.
   - For each subexpression, be sure to call `Sema::CheckPlaceholderExpr()`
     to deal with "weird" expressions that don't behave well as subexpressions.
     Then, determine whether you need to perform lvalue-to-rvalue conversions
     (`Sema::DefaultLvalueConversions`) or the usual unary conversions
     (`Sema::UsualUnaryConversions`), for places where the subexpression is
     producing a value you intend to use.
   - Your `BuildXXX` function will probably just return `ExprError()` at
     this point, since you don't have an AST. That's perfectly fine, and
     shouldn't impact your testing.

3. Introduce an AST node for your new expression. This starts with declaring
   the node in `include/clang/Basic/StmtNodes.td` and creating a new class for your
   expression in the appropriate `include/clang/AST/Expr*.h` header. It's best to
   look at the class for a similar expression to get ideas, and there are some
   specific things to watch for:

   - If you need to allocate memory, use the `ASTContext` allocator to
     allocate memory. Never use raw `malloc` or `new`, and never hold any
     resources in an AST node, because the destructor of an AST node is never
     called.
   - Make sure that `getSourceRange()` covers the exact source range of your
     expression. This is needed for diagnostics and for IDE support.
   - Make sure that `children()` visits all of the subexpressions. This is
     important for a number of features (e.g., IDE support, C++ variadic
     templates). If you have sub-types, you'll also need to visit those
     sub-types in `RecursiveASTVisitor`.
   - Add printing support (`StmtPrinter.cpp`) for your expression.
   - Add profiling support (`StmtProfile.cpp`) for your AST node, noting the
     distinguishing (non-source location) characteristics of an instance of
     your expression. Omitting this step will lead to hard-to-diagnose
     failures regarding matching of template declarations.
   - Add serialization support (`ASTReaderStmt.cpp`, `ASTWriterStmt.cpp`)
     for your AST node.

4. Teach semantic analysis to build your AST node. At this point, you can wire
   up your `Sema::BuildXXX` function to actually create your AST. A few
   things to check at this point:

   - If your expression can construct a new C++ class or return a new
     Objective-C object, be sure to update and then call
     `Sema::MaybeBindToTemporary` for your just-created AST node to be sure
     that the object gets properly destructed. An easy way to test this is to
     return a C++ class with a private destructor: semantic analysis should
     flag an error here with the attempt to call the destructor.
   - Inspect the generated AST by printing it using `clang -cc1 -ast-print`,
     to make sure you're capturing all of the important information about how
     the AST was written.
   - Inspect the generated AST under `clang -cc1 -ast-dump` to verify that
     all of the types in the generated AST line up the way you want them.
     Remember that clients of the AST should never have to "think" to
     understand what's going on. For example, all implicit conversions should
     show up explicitly in the AST.
   - Write tests that use your expression as a subexpression of other,
     well-known expressions. Can you call a function using your expression as
     an argument? Can you use the ternary operator?

5. Teach code generation to create IR to your AST node. This step is the first
   (and only) that requires knowledge of LLVM IR. There are several things to
   keep in mind:

   - Code generation is separated into scalar/aggregate/complex and
     lvalue/rvalue paths, depending on what kind of result your expression
     produces. On occasion, this requires some careful factoring of code to
     avoid duplication.
   - `CodeGenFunction` contains functions `ConvertType` and
     `ConvertTypeForMem` that convert Clang's types (`clang::Type*` or
     `clang::QualType`) to LLVM types. Use the former for values, and the
     latter for memory locations: test with the C++ "`bool`" type to check
     this. If you find that you are having to use LLVM bitcasts to make the
     subexpressions of your expression have the type that your expression
     expects, STOP! Go fix semantic analysis and the AST so that you don't
     need these bitcasts.
   - The `CodeGenFunction` class has a number of helper functions to make
     certain operations easy, such as generating code to produce an lvalue or
     an rvalue, or to initialize a memory location with a given value. Prefer
     to use these functions rather than directly writing loads and stores,
     because these functions take care of some of the tricky details for you
     (e.g., for exceptions).
   - If your expression requires some special behavior in the event of an
     exception, look at the `push*Cleanup` functions in `CodeGenFunction`
     to introduce a cleanup. You shouldn't have to deal with
     exception-handling directly.
   - Testing is extremely important in IR generation. Use `clang -cc1
     -emit-llvm` and [FileCheck](https://llvm.org/docs/CommandGuide/FileCheck.html) to verify that you're
     generating the right IR.

6. Teach template instantiation how to cope with your AST node, which requires
   some fairly simple code:

   - Make sure that your expression's constructor properly computes the flags
     for type dependence (i.e., the type your expression produces can change
     from one instantiation to the next), value dependence (i.e., the constant
     value your expression produces can change from one instantiation to the
     next), instantiation dependence (i.e., a template parameter occurs
     anywhere in your expression), and whether your expression contains a
     parameter pack (for variadic templates). Often, computing these flags
     just means combining the results from the various types and
     subexpressions.
   - Add `TransformXXX` and `RebuildXXX` functions to the `TreeTransform`
     class template in `Sema`. `TransformXXX` should (recursively)
     transform all of the subexpressions and types within your expression,
     using `getDerived().TransformYYY`. If all of the subexpressions and
     types transform without error, it will then call the `RebuildXXX`
     function, which will in turn call `getSema().BuildXXX` to perform
     semantic analysis and build your expression.
   - To test template instantiation, take those tests you wrote to make sure
     that you were type checking with type-dependent expressions and dependent
     types (from step #2) and instantiate those templates with various types,
     some of which type-check and some that don't, and test the error messages
     in each case.

7. There are some "extras" that make other features work better. It's worth
   handling these extras to give your expression complete integration into
   Clang:

   - Add code completion support for your expression in
     `SemaCodeComplete.cpp`.
   - If your expression has types in it, or has any "interesting" features
     other than subexpressions, extend libclang's `CursorVisitor` to provide
     proper visitation for your expression, enabling various IDE features such
     as syntax highlighting, cross-referencing, and so on. The
     `c-index-test` helper program can be used to test these features.

### Testing

All functional changes to Clang should come with test coverage demonstrating
the change in behavior. There are four kinds of tests:

- Unit tests: such tests are placed in `clang/test/unittest`.
- Diagnostic tests: such tests ensures that only specific diagnostics are
  emitted at specific source lines. Those tests are using `-verify` mode of
  `-cc1`, which is described below in
  `"Verifying Diagnostics"`. Additional
  provisions for tests for C++ defect reports are described in
  `"C++ Defect Report Tests"` section.
- AST dump tests: such tests pass printable AST output to the
  [FileCheck](https://llvm.org/docs/CommandGuide/FileCheck.html) utility,
  which check presence of certain patterns (or lack of thereof).
- LLVM IR tests: in such tests, the LLVM IR output of Clang is checked, which
  is needed in cases when checking diagnostics is not sufficient (e.g. when
  testing exception handling or object lifetime). Such tests pass LLVM IR
  output to the
  [FileCheck](https://llvm.org/docs/CommandGuide/FileCheck.html) utility,
  which check the presence of certain IR patterns (or lack of thereof).

#### Verifying Diagnostics

Clang `-cc1` supports the `-verify` command line option as a way to
validate diagnostic behavior. This option will use special comments, called
directives, within the test file to verify that expected diagnostics appear in
the correct source locations. If all of the expected diagnostics match the
actual output of Clang, then the invocation will return normally. If there are
discrepancies between the expected and actual output, Clang will emit detailed
information about which expected diagnostics were not seen or which unexpected
diagnostics were seen, etc. A complete example is:

```c++
// RUN: %clang_cc1 -verify %s
int A = B; // expected-error {{use of undeclared identifier 'B'}}
```

If the test is run and the expected error is emitted on the expected line, the
diagnostic verifier will pass. However, if the expected error does not appear
or appears in a different location than expected, or if additional diagnostics
appear, the diagnostic verifier will fail and emit information as to why.

##### Directive Syntax

Syntax description of the directives is the following:

Where:

- `prefix` is "expected" or a custom string
  (`Custom Prefixes`).
- `delimiter-open` and `delimiter-close` have to have the same length
  (`Diagnostic Text`).
- `file-path` is relative or absolte path to a file
  (`Diagnostic Location`).
- `marker-name` is name of the marker placed somewhere in the source file
  (`Diagnostic Location`).
- `diagnostic-text` is text of the expected diagnostic
  (`Diagnostic Text`).

Examples:

- `// expected-note {{declared here}}`
  One note `declared here` has to be issued on the same line as the
  directive.
- `// expected-note {{{declared here}}}`
  Same as above, but uses additional delimiters for diagnostic text.
- `// expected-error@+1 0-1 {{expected identifier or '{'}}`
  Zero or one error `expected identifier or '{'` has to be issued on the next
  line after the directive zero or one time.
- `// cxx98-17-warning@#func-decl + {{target exception specification is not superset of source}}`
  One or more warnings
  `target exception specification is not superset of source` has to be issued
  on the line that has `// #func-decl` comment one or more times when CLI
  option `-verify=cxx98-17` is passed.
- `// expected-note@* 1 {{file entered}}`
  One note `file entered` has to be issued somewhere in the source file.
- `// expected-note@decls.h:2 {{previous declaration is here}}`
  One note `previous declaration is here` has to be issued at `decl.h`
  line 2.
- `// cxx11-17-error-re@-1 {{no matching constructor for initialization of 'A' (aka '(lambda at {{.+}})')}}`
  One error
  `no matching constructor for initialization of 'A' (aka '(lambda at <source location>)')`
  (ignoring the exact source location) has to be issued on the previous line
  before the directive when CLI option `-verify=cxx11-17` is passed.

##### Custom Prefixes

The `-verify` command optionally accepts a comma-delimited list of one or
more verification prefixes that can be used to craft those special comments.
Each prefix must start with a letter and contain only alphanumeric characters,
hyphens, and underscores. `-verify` by itself is equivalent to
`-verify=expected`, meaning that special comments will start with
`expected`. Using different prefixes makes it easier to have separate
`RUN:` lines in the same test file which result in differing diagnostic
behavior. For example:

```c++
// RUN: %clang_cc1 -verify=foo,bar %s

int A = B; // foo-error {{use of undeclared identifier 'B'}}
int C = D; // bar-error {{use of undeclared identifier 'D'}}
int E = F; // expected-error {{use of undeclared identifier 'F'}}
```

The verifier will recognize `foo-error` and `bar-error` as special comments
but will not recognize `expected-error` as one because the `-verify` line
does not contain that as a prefix. Thus, this test would fail verification
because an unexpected diagnostic would appear on the declaration of `E`.

Multiple occurrences accumulate prefixes. For example,
`-verify -verify=foo,bar -verify=baz` is equivalent to
`-verify=expected,foo,bar,baz`.

#### Diagnostic Location

Indicating that a line expects an error or a warning is easy. Put a comment
on the line that has the diagnostic, use
`expected-{error,warning,remark,note}` to tag if it's an expected error,
warning, remark, or note (respectively), and place the expected text between
`{{` and `}}` markers. The full text doesn't have to be included, only
enough to ensure that the correct diagnostic was emitted. (Note: full text
should be included in test cases unless there is a compelling reason to use
truncated text instead.)

For a full description of the matching behavior, including more complex
matching scenarios, see `"Diagnostic text"` below.

Here's an example of the most commonly used way to specify expected
diagnostics:

```c++
int A = B; // expected-error {{use of undeclared identifier 'B'}}
```

You can place as many diagnostics on one line as you wish. To make the code
more readable, you can use backslashes to separate out the diagnostics into
multiple lines.

Alternatively, it is possible to specify the line on which the diagnostic
should appear by appending `@<line>` to `expected-<type>`, for example:

```c++
#warning some text
// expected-warning@10 {{some text}}
```

The line number may be absolute (as above), or relative to the current line by
prefixing the number with either `+` or `-`.

If the diagnostic is generated in a separate file, for example in a shared
header file, it may be beneficial to be able to declare the file in which the
diagnostic will appear, rather than placing the `expected-*` directive in the
actual file itself. This can be done using the following syntax:

```c++
// expected-error@path/include.h:15 {{error message}}
```

The path can be absolute or relative and the same search paths will be used as
for `#include` directives. The line number in an external file may be
substituted with `*` meaning that any line number will match (useful where
the included file is, for example, a system header where the actual line number
may change and is not critical).

As an alternative to specifying a fixed line number, the location of a
diagnostic can instead be indicated by a marker of the form `#<marker>`.
Markers are specified by including them in a comment, and then referenced by
appending the marker to the diagnostic with `@#<marker>`, as with:

```c++
#warning some text  // #1
// ... other code ...
// expected-warning@#1 {{some text}}
```

The name of a marker used in a directive must be unique within the compilation.

##### Quantifiers

The simple syntax above allows each specification to match exactly one
diagnostic. You can use the extended syntax to customize this. The extended
syntax is `expected-<type> <n> {{diag text}}`, where `<type>` is one of
`error`, `warning`, `remark`, or `note`, and `<n>` is a positive
integer. This allows the diagnostic to appear as many times as specified. For
example:

```c++
void f(); // expected-note 2 {{previous declaration is here}}
```

Where the diagnostic is expected to occur a minimum number of times, this can
be specified by appending a `+` to the number. For example:

```c++
void f(); // expected-note 0+ {{previous declaration is here}}
void g(); // expected-note 1+ {{previous declaration is here}}
```

In the first example, the diagnostic becomes optional, i.e., it will be
swallowed if it occurs, but will not generate an error if it does not occur. In
the second example, the diagnostic must occur at least once. As a short-hand,
"one or more" can be specified simply by `+`. For example:

```c++
void g(); // expected-note + {{previous declaration is here}}
```

A range can also be specified by `<n>-<m>`. For example:

```c++
void f(); // expected-note 0-1 {{previous declaration is here}}
```

In this example, the diagnostic may appear only once, if at all.

##### Diagnostic Text

The default matching mode is simple string, which looks for the expected text
that appears between the first `{{` and `}}` pair of the comment. The string is
interpreted just as-is, with one exception: the sequence `\n` is converted to a
single newline character. This mode matches the emitted diagnostic when the
text appears as a substring at any position of the emitted message.

To enable matching against desired strings that contain `}}` or `{{`, the
string-mode parser accepts opening delimiters of more than two curly braces,
like `{{{`. It then looks for a closing delimiter of equal "width" (i.e `}}}`).
For example:

```c++
// expected-note {{{evaluates to '{{2, 3, 4}} == {0, 3, 4}'}}}
```

The intent is to allow the delimiter to be wider than the longest `{` or `}`
brace sequence in the content, so that if your expected text contains `{{{`
(three braces) it may be delimited with `{{{{` (four braces), and so on.

Regex matching mode may be selected by appending `-re` to the diagnostic type
and including regexes wrapped in double curly braces (`{{` and `}}`) in the
directive, such as:

```text
expected-error-re {{format specifies type 'wchar_t **' (aka '{{.+}}')}}
```

Examples matching error: "variable has incomplete type 'struct s'"

```c++
// expected-error {{variable has incomplete type 'struct s'}}
// expected-error {{variable has incomplete type}}
// expected-error {{{variable has incomplete type}}}
// expected-error {{{{variable has incomplete type}}}}

// expected-error-re {{variable has type 'struct {{.}}'}}
// expected-error-re {{variable has type 'struct {{.*}}'}}
// expected-error-re {{variable has type 'struct {{(.*)}}'}}
// expected-error-re {{variable has type 'struct{{[[:space:]](.*)}}'}}
```

##### Verifying the Directives

Clang `-cc1` also has `-verify-directives` mode, which can be enabled
alongside `-verify` to place additional restrictions on directives,
and strives to improve readability of the expected compiler output
for reviewers and future readers, but makes it a bit harder to write the test:

- Diagnostic text specified in a directive has to be a full match.
- Lexical order of directives has to match the order in which diagnostics are
  emitted.
- Each directive has to match exactly one diagnostic.
- Wildcards (`*`) are not allowed in the diagnostic location.

Most of the tests can be adapted to use this mode, but for some tests
it's not possible. Typical problems and their solutions are listed below.

- **Diagnostic is issued only sometimes.**
  The cause of variance needs to be identified and captured. Typically it is
  either a compiler option like language mode, in which case an additional
  custom prefix should be sufficient, or platform, in which case a triple has
  to be explicitly passed in command-line arguments.
- **Template instantiations at the end of translation unit.**
  Instantiations at the end of the TU cause associated diagnostics to appear
  too late. Instantiations need to happen before the next directive, and when
  it is possible, it still takes some creativity to achieve, especially in
  C++98 mode. Typical solutions include explicit template instantiations,
  manifestly constant-evaluated expressions, `enable_if`, and removing
  template parameters altogether.
- **Analysis-based warnings.** Some warnings, like `-Wunused`, are based
  on CFG analysis and are emitted later than e.g. parser would emit them,
  because some lookahead is required to collect all the necessary information
  for such analysis. Not much can be done in this case.
- **Lambdas.** When lambda is mentioned in diagnostic message, it is identified
  by its source location, which is typically not salient for the test,
  and would make it overspecified. In this case regex match can be used to skip
  over source location.

#### C++ Defect Report Tests

C++ Defect Report tests are placed in `clang/test/CXX/drs` directory, which
consists of two types of files:

- files where tests are grouped by 100 by issue number, e.g. `cwg15xx.cpp`
  ("big files");
- files with individual tests or smaller groups of tests, e.g. `cwg177x.cpp`
  or `cwg787.cpp`.

C++ defect report tests are run in all language modes available via `-std=`,
except for modes with GNU extensions and `c++03`, as it is synonymous to
`c++98`. Exceptions, pedantic errors, and `-verify-directives` are enabled.

Big files are where most of the tests end up being placed to save on process
startup cost during test runs. Big files also serve as an index of tests:
even if test is placed in its individual file, it's still mentioned in the
big file where this test would be placed otherwise. Big files need all tests
to work with the same set of compiler options specified in RUN lines, but
sometimes tests need special provisions, in which case they should be placed
in their own file. Typical reasons for that include:

- **Test is checking AST dump or LLVM IR.** We don't yet know how
  to concatenate FileCheck directives from multiple tests into a single file
  without avoiding test interference.
- **Test is not compatible with `-verify-directives`.** For instance, some
  tests can't be rewritten to prevent instantiations at the end of TU.
- **Test needs C++20 modules.** Such tests require special RUN lines to compile
  modules in the right order.
- **Test prevents compiler from checking subsequent tests.** In some cases
  that involve templates Clang refuses to recover from expected errors and will
  skip over expected errors in subsequent tests.

C++ defect report tests make heavy use of markers. Marker names need to
be prefixed with `cwgNNN-`, where NNN is number of the core issue being
tested. This is especially needed in big files, because all markers share
the same namespace.

Some diagnostics are expected only in certain language modes. This in handled
in two parts. First, C++ defect report tests share a common pool of custom
prefixes:

- `expected` for diagnostics issued in all language modes;
- `cxxNN` (e.g. `cxx98`) for diagnostics issued only in one language mode;
- `since-cxxNN` (e.g. `since-cxx11`) for diagnostics that are issued
  in a certain language mode and all newer language modes;
- `cxxNN-MM` (e.g. `cxx98-14`) for diagnostics that appear in all language
  modes within a certain range.

Second, parts of tests that test features not universally available in all
language modes are guarded with `#if __cplusplus`. Prefixes of directives
in such parts need to reflect the latest `#if __cplusplus` guard to make
tests require less context to understand, even though this is not strictly
necessary to make the test work:

```c++
#if __cplusplus >= 201103L
enum : int { a };
enum class { b };
// since-cxx11-error@-1 {{scoped enumeration requires a name}}
#endif
```

On top of `-verify-directives`, C++ defect report tests use the following
conventions to make it easier to reconstruct compiler output while looking at
directives:

- Errors and warnings are placed on the next line after the line they are
  expecting a diagnostic at, and at the same indentation.

  ```c++
  namespace X::Y {}
  // cxx98-14-error@-1 {{nested namespace definition is a C++17 extension; define each namespace separately}}
  namespace X {
    namespace X::Y {}
    // cxx98-14-error@-1 {{nested namespace definition is a C++17 extension; define each namespace separately}}
  }
  ```

- Directives that are placed right after the line they are expecting
  a diagnostic at use relative offsets (`@-1`, `@-2`, and so on),
  as long as it's obvious that all relative offsets point to the same line.
  If there is a feeling readers would start counting lines to make sure
  they know where the diagnostic is expected, markers should be used instead.

  ```c++
  bool b = (void(*)(S, S))operator- < (void(*)(S, S))operator-;
  // cxx98-17-warning@-1 {{ordered comparison of function pointers ('void (*)(S, S)' and 'void (*)(S, S)')}}
  // cxx20-23-error@-2 {{expected '>'}}
  //   cxx20-23-note@-3 {{to match this '<'}}

  int *q = new int[T()]; // #cwg299-q
  // cxx98-11-error@#cwg299-q {{ambiguous conversion of array size expression of type 'T' to an integral or enumeration type}}
  //   cxx98-11-note@#cwg299-int {{conversion to integral type 'int' declared here}}
  //   cxx98-11-note@#cwg299-ushort {{conversion to integral type 'unsigned short' declared here}}
  // since-cxx14-error-re@#cwg299-q {{conversion from 'T' to '__size_t' (aka 'unsigned {{long long|long|int}}') is ambiguous}}
  //   since-cxx14-note@#cwg299-int {{candidate function}}
  //   since-cxx14-note@#cwg299-ushort {{candidate function}}
  ```

- Notes and remarks are indented by two spaces relative to the error or warning
  they are attached to.

  ```c++
  void (*p)() throw(int) = &f; // #cwg92-p
  // since-cxx17-error@#cwg92-p {{ISO C++17 does not allow dynamic exception specifications}}
  //   since-cxx17-note@#cwg92-p {{use 'noexcept(false)' instead}}
  // cxx98-14-error@#cwg92-p {{target exception specification is not superset of source}}
  ```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/InternalsManual.html. Licence: Apache-2.0 with LLVM exceptions.
