# "Clang" CFE Internals Manual: The AST Library

### Design philosophy

#### Immutability

Clang AST nodes (types, declarations, statements, expressions, and so on) are
generally designed to be immutable once created. This provides a number of key
benefits:

- Canonicalization of the "meaning" of nodes is possible as soon as the nodes
  are created, and is not invalidated by later addition of more information.
  For example, we `canonicalize types`, and use a
  canonicalized representation of expressions when determining whether two
  function template declarations involving dependent expressions declare the
  same entity.
- AST nodes can be reused when they have the same meaning. For example, we
  reuse `Type` nodes when representing the same type (but maintain separate
  `TypeLoc`s for each instance where a type is written), and we reuse
  non-dependent `Stmt` and `Expr` nodes across instantiations of a
  template.
- Serialization and deserialization of the AST to/from AST files is simpler:
  we do not need to track modifications made to AST nodes imported from AST
  files and serialize separate "update records".

There are unfortunately exceptions to this general approach, such as:

- The first declaration of a redeclarable entity maintains a pointer to the
  most recent declaration of that entity, which naturally needs to change as
  more declarations are parsed.
- Name lookup tables in declaration contexts change after the namespace
  declaration is formed.
- We attempt to maintain only a single declaration for an instantiation of a
  template, rather than having distinct declarations for an instantiation of
  the declaration versus the definition, so template instantiation often
  updates parts of existing declarations.
- Some parts of declarations are required to be instantiated separately (this
  includes default arguments and exception specifications), and such
  instantiations update the existing declaration.

These cases tend to be fragile; mutable AST state should be avoided where
possible.

As a consequence of this design principle, we typically do not provide setters
for AST state. (Some are provided for short-term modifications intended to be
used immediately after an AST node is created and before it's "published" as
part of the complete AST, or where language semantics require after-the-fact
updates.)

#### Faithfulness

The AST intends to provide a representation of the program that is faithful to
the original source. We intend for it to be possible to write refactoring tools
using only information stored in, or easily reconstructible from, the Clang AST.
This means that the AST representation should either not desugar source-level
constructs to simpler forms, or -- where made necessary by language semantics
or a clear engineering tradeoff -- should desugar minimally and wrap the result
in a construct representing the original source form.

For example, `CXXForRangeStmt` directly represents the syntactic form of a
range-based for statement but also holds a semantic representation of the
range declaration and iterator declarations. It does not contain a
fully-desugared `ForStmt`, however.

Some AST nodes (for example, `ParenExpr`) represent only syntax, and others
(for example, `ImplicitCastExpr`) represent only semantics, but most nodes
will represent a combination of syntax and associated semantics. Inheritance
is typically used when representing different (but related) syntaxes for nodes
with the same or similar semantics.

### The `Type` class and its subclasses

The `Type` class (and its subclasses) is an important part of the AST.
Types are accessed through the `ASTContext` class, which implicitly creates
and uniques them as they are needed. Types have a couple of non-obvious
features: 1) they do not capture type qualifiers like `const` or `volatile`
(see `QualType`), and 2) they implicitly capture typedef
information. Once created, types are immutable (unlike decls).

Typedefs in C make semantic analysis a bit more complex than it would be without
them. The issue is that we want to capture typedef information and represent it
in the AST perfectly, but the semantics of operations need to "see through"
typedefs. For example, consider this code:

```c++
void func() {
  typedef int foo;
  foo X, *Y;
  typedef foo *bar;
  bar Z;
  *X; // error
  **Y; // error
  **Z; // error
}
```

The code above is illegal, and thus we expect there to be diagnostics emitted
on the annotated lines. In this example, we expect to get:

```text
test.c:6:1: error: indirection requires pointer operand ('foo' invalid)
  *X; // error
  ^~
test.c:7:1: error: indirection requires pointer operand ('foo' invalid)
  **Y; // error
  ^~~
test.c:8:1: error: indirection requires pointer operand ('foo' invalid)
  **Z; // error
  ^~~
```

While this example is somewhat silly, it illustrates the point: we want to
retain typedef information where possible, so that we can emit errors about
"`std::string`" instead of "`std::basic_string<char, std:...`". Doing this
requires properly keeping typedef information (for example, the type of `X`
is "`foo`", not "`int`"), and requires properly propagating it through the
various operators (for example, the type of `*Y` is "`foo`", not
"`int`"). In order to retain this information, the type of these expressions
is an instance of the `TypedefType` class, which indicates that the type of
these expressions is a typedef for "`foo`".

Representing types like this is great for diagnostics because the
user-specified type is always immediately available. There are two problems
with this: first, various semantic checks need to make judgements about the
*actual structure* of a type, ignoring typedefs. Second, we need an efficient
way to query whether two types are structurally identical to each other,
ignoring typedefs. The solution to both of these problems is the idea of
canonical types.

#### Canonical Types

Every instance of the `Type` class contains a canonical type pointer. For
simple types with no typedefs involved (e.g., "`int`", "`int*`",
"`int**`"), the type just points to itself. For types that have a typedef
somewhere in their structure (e.g., "`foo`", "`foo*`", "`foo**`",
"`bar`"), the canonical type pointer points to their structurally equivalent
type without any typedefs (e.g., "`int`", "`int*`", "`int**`", and
"`int*`" respectively).

This design provides a constant time operation (dereferencing the canonical type
pointer) that gives us access to the structure of types. For example, we can
trivially tell that "`bar`" and "`foo*`" are the same type by dereferencing
their canonical type pointers and doing a pointer comparison (they both point
to the single "`int*`" type).

Canonical types and typedef types bring up some complexities that must be
carefully managed. Specifically, the `isa`/`cast`/`dyn_cast` operators
generally shouldn't be used in code that is inspecting the AST. For example,
when type checking the indirection operator (unary "`*`" on a pointer), the
type checker must verify that the operand has a pointer type. It would not be
correct to check that with "`isa<PointerType>(SubExpr->getType())`", because
this predicate would fail if the subexpression had a typedef type.

The solution to this problem is a set of helper methods on `Type`, used to
check their properties. In this case, it would be correct to use
"`SubExpr->getType()->isPointerType()`" to do the check. This predicate will
return true if the *canonical type is a pointer*, which is true any time the
type is structurally a pointer type. The only hard part here is remembering
not to use the `isa`/`cast`/`dyn_cast` operations.

The second problem we face is how to get access to the pointer type once we
know it exists. To continue the example, the result type of the indirection
operator is the pointee type of the subexpression. In order to determine the
type, we need to get the instance of `PointerType` that best captures the
typedef information in the program. If the type of the expression is literally
a `PointerType`, we can return that; otherwise, we have to dig through the
typedefs to find the pointer type. For example, if the subexpression had type
"`foo*`", we could return that type as the result. If the subexpression had
type "`bar`", we want to return "`foo*`" (note that we do *not* want
"`int*`"). In order to provide all of this, `Type` has a `getAsPointerType()`
method that checks whether the type is structurally a `PointerType` and, if so,
returns the best one. If not, it returns a null pointer.

This structure is somewhat mystical, but after meditating on it, it will make
sense to you :).

### The `QualType` class

The `QualType` class is designed as a trivial value class that is small,
passed by-value and is efficient to query. The idea of `QualType` is that it
stores the type qualifiers (`const`, `volatile`, `restrict`, plus some
extended qualifiers required by language extensions) separately from the types
themselves. `QualType` is conceptually a pair of "`Type*`" and the bits
for these type qualifiers.

By storing the type qualifiers as bits in the conceptual pair, it is extremely
efficient to get the set of qualifiers on a `QualType` (just return the field
of the pair), add a type qualifier (which is a trivial constant-time operation
that sets a bit), and remove one or more type qualifiers (just return a
`QualType` with the bitfield set to empty).

Further, because the bits are stored outside of the type itself, we do not need
to create duplicates of types with different sets of qualifiers (i.e., there is
only a single heap allocated "`int`" type: "`const int`" and "`volatile
const int`" both point to the same heap allocated "`int`" type). This
reduces the heap size used to represent bits and also means we do not have to
consider qualifiers when uniquing types (`Type` does not even
contain qualifiers).

In practice, the two most common type qualifiers (`const` and `restrict`)
are stored in the low bits of the pointer to the `Type` object, together with
a flag indicating whether extended qualifiers are present (which must be
heap-allocated). This means that `QualType` is exactly the same size as a
pointer.

### Declaration names

The `DeclarationName` class represents the name of a declaration in Clang.
Declarations in the C family of languages can take several different forms.
Most declarations are named by simple identifiers, e.g., "`f`" and "`x`" in
the function declaration `f(int x)`. In C++, declaration names can also name
class constructors ("`Class`" in `struct Class { Class(); }`), class
destructors ("`~Class`"), overloaded operator names ("`operator+`"), and
conversion functions ("`operator void const *`"). In Objective-C,
declaration names can refer to the names of Objective-C methods, which involve
the method name and the parameters, collectively called a *selector*, e.g.,
"`setWidth:height:`". Since all of these kinds of entities --- variables,
functions, Objective-C methods, C++ constructors, destructors, and operators
--- are represented as subclasses of Clang's common `NamedDecl` class,
`DeclarationName` is designed to efficiently represent any kind of name.

Given a `DeclarationName` `N`, `N.getNameKind()` will produce a value
that describes what kind of name `N` stores. There are 10 options (all of
the names are inside the `DeclarationName` class).

`Identifier`

: The name is a simple identifier. Use `N.getAsIdentifierInfo()` to retrieve
  the corresponding `IdentifierInfo*` pointing to the actual identifier.

`ObjCZeroArgSelector`, `ObjCOneArgSelector`, `ObjCMultiArgSelector`

: The name is an Objective-C selector, which can be retrieved as a `Selector`
  instance via `N.getObjCSelector()`. The three possible name kinds for
  Objective-C reflect an optimization within the `DeclarationName` class:
  both zero- and one-argument selectors are stored as a masked
  `IdentifierInfo` pointer, and therefore require very little space, since
  zero- and one-argument selectors are far more common than multi-argument
  selectors (which use a different structure).

`CXXConstructorName`

: The name is a C++ constructor name. Use `N.getCXXNameType()` to retrieve
  the `type` that this constructor is meant to construct. The
  type is always the canonical type, since all constructors for a given type
  have the same name.

`CXXDestructorName`

: The name is a C++ destructor name. Use `N.getCXXNameType()` to retrieve
  the `type` whose destructor is being named. This type is
  always a canonical type.

`CXXConversionFunctionName`

: The name is a C++ conversion function. Conversion functions are named
  according to the type they convert to, e.g., "`operator void const *`".
  Use `N.getCXXNameType()` to retrieve the type that this conversion function
  converts to. This type is always a canonical type.

`CXXOperatorName`

: The name is a C++ overloaded operator name. Overloaded operators are named
  according to their spelling, e.g., "`operator+`" or "`operator new []`".
  Use `N.getCXXOverloadedOperator()` to retrieve the overloaded operator (a
  value of type `OverloadedOperatorKind`).

`CXXLiteralOperatorName`

: The name is a C++11 user-defined literal operator. User-defined
  Literal operators are named according to the suffix they define,
  e.g., "`_foo`" for "`operator "" _foo`". Use
  `N.getCXXLiteralIdentifier()` to retrieve the corresponding
  `IdentifierInfo*` pointing to the identifier.

`CXXUsingDirective`

: The name is a C++ using directive. Using directives are not really
  NamedDecls, in that they all have the same name, but they are
  implemented as such in order to store them in DeclContext
  effectively.

`DeclarationName`s are cheap to create, copy, and compare. They require
only a single pointer's worth of storage in the common cases (identifiers,
zero- and one-argument Objective-C selectors) and use dense, uniqued storage
for the other kinds of names. Two `DeclarationName`s can be compared for
equality (`==`, `!=`) using a simple bitwise comparison, can be ordered
with `<`, `>`, `<=`, and `>=` (which provide a lexicographical ordering
for normal identifiers but an unspecified ordering for other kinds of names),
and can be placed into LLVM `DenseMap`s and `DenseSet`s.

`DeclarationName` instances can be created in different ways depending on
what kind of name the instance will store. Normal identifiers
(`IdentifierInfo` pointers) and Objective-C selectors (`Selector`) can be
implicitly converted to `DeclarationNames`. Names for C++ constructors,
destructors, conversion functions, and overloaded operators can be retrieved
from the `DeclarationNameTable`, an instance of which is available as
`ASTContext::DeclarationNames`. The member functions `getCXXConstructorName`,
`getCXXDestructorName`, `getCXXConversionFunctionName`, and
`getCXXOperatorName`, respectively, return `DeclarationName` instances for the
four kinds of C++ special function names.

### Declaration contexts

Every declaration in a program exists within some *declaration context*, such
as a translation unit, namespace, class, or function. Declaration contexts in
Clang are represented by the `DeclContext` class, from which the various
declaration-context AST nodes (`TranslationUnitDecl`, `NamespaceDecl`,
`RecordDecl`, `FunctionDecl`, etc.) will derive. The `DeclContext` class
provides several facilities common to each declaration context:

Source-centric vs. Semantics-centric View of Declarations

: `DeclContext` provides two views of the declarations stored within a
  declaration context. The source-centric view accurately represents the
  program source code as written, including multiple declarations of entities
  where present (see the section `Redeclarations and Overloads`), while the semantics-centric view represents the program
  semantics. The two views are kept synchronized by semantic analysis while
  the ASTs are being constructed.

Storage of declarations within that context

: Every declaration context can contain some number of declarations. For
  example, a C++ class (represented by `RecordDecl`) contains various member
  functions, fields, nested types, and so on. All of these declarations will
  be stored within the `DeclContext`, and one can iterate over the
  declarations via \[`DeclContext::decls_begin()`,
  `DeclContext::decls_end()`). This mechanism provides the source-centric
  view of declarations in the context.

Lookup of declarations within that context

: The `DeclContext` structure provides efficient name lookup for names within
  that declaration context. For example, if `N` is a namespace we can look
  for the name `N::f` using `DeclContext::lookup`. The lookup itself is
  based on a lazily-constructed array (for declaration contexts with a small
  number of declarations) or hash table (for declaration contexts with more
  declarations). The lookup operation provides the semantics-centric view of
  the declarations in the context.

Ownership of declarations

: The `DeclContext` owns all of the declarations that were declared within
  its declaration context, and is responsible for the management of their
  memory as well as their (de-)serialization.

All declarations are stored within a declaration context, and one can query
information about the context in which each declaration lives. One can
retrieve the `DeclContext` that contains a particular `Decl` using
`Decl::getDeclContext`. However, see the section
`LexicalAndSemanticContexts` for more information about how to interpret
this context information.

#### Redeclarations and Overloads

Within a translation unit, it is common for an entity to be declared several
times. For example, we might declare a function "`f`" and then later
re-declare it as part of an inlined definition:

```c++
void f(int x, int y, int z = 1);

inline void f(int x, int y, int z) { /* ...  */ }
```

The representation of "`f`" differs in the source-centric and
semantics-centric views of a declaration context. In the source-centric view,
all redeclarations will be present, in the order they occurred in the source
code, making this view suitable for clients that wish to see the structure of
the source code. In the semantics-centric view, only the most recent "`f`"
will be found by the lookup, since it effectively replaces the first
declaration of "`f`".

(Note that because `f` can be redeclared at block scope, or in a friend
declaration, etc., it is possible that the declaration of `f` found by name
lookup will not be the most recent one.)

In the semantics-centric view, overloading of functions is represented
explicitly. For example, given two declarations of a function "`g`" that are
overloaded, e.g.,

```c++
void g();
void g(int);
```

the `DeclContext::lookup` operation will return a `DeclContext::lookup_result`
that contains a range of iterators over declarations of "`g`". Clients that
perform semantic analysis on a program that is not concerned with the actual
source code will primarily use this semantics-centric view.

#### Lexical and Semantic Contexts

Each declaration has two potentially different declaration contexts: a
*lexical* context, which corresponds to the source-centric view of the
declaration context, and a *semantic* context, which corresponds to the
semantics-centric view. The lexical context is accessible via
`Decl::getLexicalDeclContext` while the semantic context is accessible via
`Decl::getDeclContext`, both of which return `DeclContext` pointers. For
most declarations, the two contexts are identical. For example:

```c++
class X {
public:
  void f(int x);
};
```

Here, the semantic and lexical contexts of `X::f` are the `DeclContext`
associated with the class `X` (itself stored as a `RecordDecl` AST node).
However, we can now define `X::f` out-of-line:

```c++
void X::f(int x = 17) { /* ...  */ }
```

This definition of "`f`" has different lexical and semantic contexts. The
lexical context corresponds to the declaration context in which the actual
declaration occurred in the source code, e.g., the translation unit containing
`X`. Thus, this declaration of `X::f` can be found by traversing the
declarations provided by \[`decls_begin()`, `decls_end()`) in the
translation unit.

The semantic context of `X::f` corresponds to the class `X`, since this
member function is (semantically) a member of `X`. Lookup of the name `f`
into the `DeclContext` associated with `X` will then return the definition
of `X::f` (including information about the default argument).

#### Transparent Declaration Contexts

In C and C++, there are several contexts in which names that are logically
declared inside another declaration will actually "leak" out into the enclosing
scope from the perspective of name lookup. The most obvious instance of this
behavior is in enumeration types, e.g.,

```c++
enum Color {
  Red,
  Green,
  Blue
};
```

Here, `Color` is an enumeration, which is a declaration context that contains
the enumerators `Red`, `Green`, and `Blue`. Thus, traversing the list of
declarations contained in the enumeration `Color` will yield `Red`,
`Green`, and `Blue`. However, outside of the scope of `Color` one can
name the enumerator `Red` without qualifying the name, e.g.,

```c++
Color c = Red;
```

There are other entities in C++ that provide similar behavior. For example,
linkage specifications that use curly braces:

```c++
extern "C" {
  void f(int);
  void g(int);
}
// f and g are visible here
```

For source-level accuracy, we treat the linkage specification and enumeration
type as a declaration context in which its enclosed declarations ("`Red`",
"`Green`", and "`Blue`"; "`f`" and "`g`") are declared. However, these
declarations are visible outside of the scope of the declaration context.

These language features (and several others, described below) have roughly the
same set of requirements: declarations are declared within a particular lexical
context, but the declarations are also found via name lookup in scopes
enclosing the declaration itself. This feature is implemented via
*transparent* declaration contexts (see
`DeclContext::isTransparentContext()`), whose declarations are visible in the
nearest enclosing non-transparent declaration context. This means that the
lexical context of the declaration (e.g., an enumerator) will be the
transparent `DeclContext` itself, as will the semantic context, but the
declaration will be visible in every outer context up to and including the
first non-transparent declaration context (since transparent declaration
contexts can be nested).

The transparent `DeclContext`s are:

- Enumerations (but not C++11 "scoped enumerations"):

  ```c++
  enum Color {
    Red,
    Green,
    Blue
  };
  // Red, Green, and Blue are in scope
  ```

- C++ linkage specifications:

  ```c++
  extern "C" {
    void f(int);
    void g(int);
  }
  // f and g are in scope
  ```

- Anonymous unions and structs:

  ```c++
  struct LookupTable {
    bool IsVector;
    union {
      std::vector<Item> *Vector;
      std::set<Item> *Set;
    };
  };

  LookupTable LT;
  LT.Vector = 0; // Okay: finds Vector inside the unnamed union
  ```

- C++11 inline namespaces:

  ```c++
  namespace mylib {
    inline namespace debug {
      class X;
    }
  }
  mylib::X *xp; // okay: mylib::X refers to mylib::debug::X
  ```

#### Multiply-Defined Declaration Contexts

C++ namespaces have the interesting property that
the namespace can be defined multiple times, and the declarations provided by
each namespace definition are effectively merged (from the semantic point of
view). For example, the following two code snippets are semantically
indistinguishable:

```c++
// Snippet #1:
namespace N {
  void f();
}
namespace N {
  void f(int);
}

// Snippet #2:
namespace N {
  void f();
  void f(int);
}
```

In Clang's representation, the source-centric view of declaration contexts will
actually have two separate `NamespaceDecl` nodes in Snippet #1, each of which
is a declaration context that contains a single declaration of "`f`".
However, the semantics-centric view provided by name lookup into the namespace
`N` for "`f`" will return a `DeclContext::lookup_result` that contains a
range of iterators over declarations of "`f`".

`DeclContext` manages multiply-defined declaration contexts internally. The
function `DeclContext::getPrimaryContext` retrieves the "primary" context for
a given `DeclContext` instance, which is the `DeclContext` responsible for
maintaining the lookup table used for the semantics-centric view. Given a
`DeclContext`, one can obtain the set of declaration contexts that are
semantically connected to this declaration context, in source order, including
this context (which will be the only result, for non-namespace contexts) via
`DeclContext::collectAllContexts`. Note that these functions are used
internally within the lookup and insertion methods of the `DeclContext`, so
the vast majority of clients can ignore them.

Because the same entity can be defined multiple times in different modules,
it is also possible for there to be multiple definitions of (for instance)
a `CXXRecordDecl`, all of which describe a definition of the same class.
In such a case, only one of those "definitions" is considered by Clang to be
the definition of the class, and the others are treated as non-defining
declarations that happen to also contain member declarations. Corresponding
members in each definition of such multiply-defined classes are identified
either by redeclaration chains (if the members are `Redeclarable`)
or by simply a pointer to the canonical declaration (if the declarations
are not `Redeclarable` -- in that case, a `Mergeable` base class is used
instead).

### Error Handling

Clang produces an AST even when the code contains errors. Clang won't generate
and optimize code for it, but it's used as parsing continues to detect further
errors in the input. Clang-based tools also depend on such ASTs, and IDEs in
particular benefit from a high-quality AST for broken code.

In the presence of errors, clang uses a few error-recovery strategies to present the
broken code in the AST:

- correcting errors: in cases where clang is confident about the fix, it
  provides a FixIt attaching to the error diagnostic and emits a corrected AST
  (reflecting the written code with FixIts applied). The advantage of that is to
  provide more accurate subsequent diagnostics. Typo correction is a typical
  example.
- representing invalid node: the invalid node is preserved in the AST in some
  form, e.g., when the "declaration" part of the declaration contains semantic
  errors, the Decl node is marked as invalid.
- dropping invalid node: this often happens for errors that we don’t have
  graceful recovery. Prior to Recovery AST, a mismatched-argument function call
  expression was dropped though a `CallExpr` was created for semantic analysis.

With these strategies, clang surfaces better diagnostics, and provides AST
consumers a rich AST reflecting the written source code as much as possible even
for broken code.

#### Recovery AST

The idea of Recovery AST is to use recovery nodes, which act as a placeholder to
maintain the rough structure of the parsing tree, preserve locations and
children, but have no language semantics attached to them.

For example, consider the following mismatched function call:

```c++
int NoArg();
void test(int abc) {
  NoArg(abc); // oops, mismatched function arguments.
}
```

Without Recovery AST, the invalid function call expression (and its child
expressions) would be dropped in the AST:

```
|-FunctionDecl <line:1:1, col:11> NoArg 'int ()'
`-FunctionDecl <line:2:1, line:4:1> test 'void (int)'
 |-ParmVarDecl <col:11, col:15> col:15 used abc 'int'
 `-CompoundStmt <col:20, line:4:1>
```

With Recovery AST, the AST looks like:

```
|-FunctionDecl <line:1:1, col:11> NoArg 'int ()'
`-FunctionDecl <line:2:1, line:4:1> test 'void (int)'
  |-ParmVarDecl <col:11, col:15> used abc 'int'
  `-CompoundStmt <col:20, line:4:1>
    `-RecoveryExpr <line:3:3, col:12> 'int' contains-errors
      |-UnresolvedLookupExpr <col:3> '<overloaded function type>' lvalue (ADL) = 'NoArg'
      `-DeclRefExpr <col:9> 'int' lvalue ParmVar 'abc' 'int'
```

An alternative is to use existing Exprs, e.g., CallExpr for the above example.
This would capture more call details (e.g., locations of parentheses) and allow
it to be treated uniformly with valid CallExprs. However, jamming the data we
have into CallExpr forces us to weaken its invariants, e.g., arg count may be
wrong. This would introduce a huge burden on consumers of the AST to handle such
"impossible" cases. So when we're representing (rather than correcting) errors,
we use a distinct recovery node type with extremely weak invariants instead.

`RecoveryExpr` is the only recovery node so far. In practice, broken decls
need more detailed semantics preserved (the current `Invalid` flag works
fairly well), and completely broken statements with interesting internal
structure are rare (so dropping the statements is OK).

#### Types and dependence

`RecoveryExpr` is an `Expr`, so it must have a type. In many cases the true
type can't really be known until the code is corrected (e.g., a call to a
function that doesn't exist). And it means that we can't properly perform type
checks on some containing constructs, such as `return 42 + unknownFunction()`.

To model this, we generalize the concept of dependence from C++ templates to
mean dependence on a template parameter or how an error is repaired. The
`RecoveryExpr` `unknownFunction()` has the totally unknown type
`DependentTy`, and this suppresses type-based analysis in the same way it
would inside a template.

In cases where we are confident about the concrete type (e.g., the return type
for a broken non-overloaded function call), the `RecoveryExpr` will have this
type. This allows more code to be typechecked, and produces a better AST and
more diagnostics. For example:

```C++
unknownFunction().size() // .size() is a CXXDependentScopeMemberExpr
std::string(42).size() // .size() is a resolved MemberExpr
```

Whether or not the `RecoveryExpr` has a dependent type, it is always
considered value-dependent, because its value isn't well-defined until the error
is resolved. Among other things, this means that clang doesn't emit more errors
where a RecoveryExpr is used as a constant (e.g., array size), but also won't try
to evaluate it.

#### ContainsErrors bit

Beyond the template dependence bits, we add a new “ContainsErrors” bit to
express “Does this expression or anything within it contain errors” semantic,
this bit is always set for RecoveryExpr, and propagated to other related nodes.
This provides a fast way to query whether any (recursive) child of an expression
had an error, which is often used to improve diagnostics.

```C++
// C++
void recoveryExpr(int abc) {
 unknownFunction(); // type-dependent, value-dependent, contains-errors

 std::string(42).size(); // value-dependent, contains-errors,
                         // not type-dependent, as we know the type is std::string
}
```

```C
// C
void recoveryExpr(int abc) {
  unknownVar + abc; // type-dependent, value-dependent, contains-errors
}
```

### The ASTImporter

The `ASTImporter` class imports nodes of an `ASTContext` into another
`ASTContext`. Please refer to the document `ASTImporter: Merging Clang
ASTs` for an introduction. And please read through the
high-level [description of the import
algorithm](LibASTImporter.md#algorithm-of-the-import), this is essential for
understanding further implementation details of the importer.

#### Abstract Syntax Graph

Despite the name, the Clang AST is not a tree. It is a directed graph with
cycles. One example of a cycle is the connection between a
`ClassTemplateDecl` and its "templated" `CXXRecordDecl`. The *templated*
`CXXRecordDecl` represents all the fields and methods inside the class
template, while the `ClassTemplateDecl` holds the information which is
related to being a template, i.e., template arguments, etc. We can get the
*templated* class (the `CXXRecordDecl`) of a `ClassTemplateDecl` with
`ClassTemplateDecl::getTemplatedDecl()`. And we can get back a pointer of the
"described" class template from the *templated* class:
`CXXRecordDecl::getDescribedTemplate()`. So, this is a cycle between two
nodes: between the *templated* and the *described* node. There may be various
other kinds of cycles in the AST especially in case of declarations.

#### Structural Equivalency

Importing one AST node copies that node into the destination `ASTContext`. To
copy one node means that we create a new node in the "to" context then we set
its properties to be equal to the properties of the source node. Before the
copy, we make sure that the source node is not *structurally equivalent* to any
existing node in the destination context. If it happens to be equivalent then
we skip the copy.

The informal definition of structural equivalency is the following:
Two nodes are **structurally equivalent** if they are

- builtin types and refer to the same type, e.g., `int` and `int` are
  structurally equivalent,
- function types and all their parameters have structurally equivalent types,
- record types and all their fields in order of their definition have the same
  identifier names and structurally equivalent types,
- variable or function declarations and they have the same identifier name and
  their types are structurally equivalent.

In C, two types are structurally equivalent if they are *compatible types*. For
a formal definition of *compatible types*, please refer to 6.2.7/1 in the C11
standard. However, there is no definition for *compatible types* in the C++
standard. Still, we extend the definition of structural equivalency to
templates and their instantiations similarly: besides checking the previously
mentioned properties, we have to check for equivalent template
parameters/arguments, etc.

The structural equivalent check can be and is used independently from the
ASTImporter, e.g., the `clang::Sema` class uses it also.

The equivalence of nodes may depend on the equivalency of other pairs of nodes.
Thus, the check is implemented as a parallel graph traversal. We traverse
through the nodes of both graphs at the same time. The actual implementation is
similar to breadth-first-search. Let's say we start the traverse with the
`<A,B>` pair of nodes. Whenever the traversal reaches a pair `<X,Y>` then the
following statements are true:

- A and X are nodes from the same ASTContext.

- B and Y are nodes from the same ASTContext.

- A and B may or may not be from the same ASTContext.

- if A == X and B == Y (pointer equivalency) then (there is a cycle during the
  traverse)

  - A and B are structurally equivalent if and only if

    - All dependent nodes on the path from \<A,B> to \<X,Y> are structurally
      equivalent.

When we compare two classes or enums and one of them is incomplete or has
unloaded external lexical declarations then we cannot descend to compare their
contained declarations. So in these cases they are considered equal if they
have the same names. This is the way how we compare forward declarations with
definitions.

% TODO Should we elaborate the actual implementation of the graph traversal,

% which is a very weird BFS traversal?

#### Redeclaration Chains

The early version of the `ASTImporter`'s merge mechanism squashed the
declarations, i.e., it aimed to have only one declaration instead of maintaining
a whole redeclaration chain. This early approach simply skipped importing a
function prototype, but it imported a definition. To demonstrate the problem
with this approach let's consider an empty "to" context and the following
`virtual` function declarations of `f` in the "from" context:

```c++
struct B { virtual void f(); };
void B::f() {} // <-- let's import this definition
```

If we imported the definition with the "squashing" approach then we would
end-up having one declaration which is indeed a definition, but `isVirtual()`
returns `false` for it. The reason is that the definition is indeed not
virtual, it is the property of the prototype!

Consequently, we must either set the virtual flag for the definition (but then
we create a malformed AST which the parser would never create), or we import
the whole redeclaration chain of the function. The most recent version of the
`ASTImporter` uses the latter mechanism. We do import all function
declarations - regardless of whether they are definitions or prototypes - in the order
as they appear in the "from" context.

% One definition

If we have an existing definition in the "to" context, then we cannot import
another definition, we will use the existing definition. However, we can import
prototype(s): we chain the newly imported prototype(s) to the existing
definition. Whenever we import a new prototype from a third context, that will
be added to the end of the redeclaration chain. This may result in long
redeclaration chains in certain cases, e.g., if we import from several
translation units which include the same header with the prototype.

% Squashing prototypes

To mitigate the problem of long redeclaration chains of free functions, we
could compare prototypes to see if they have the same properties and if yes
then we could merge these prototypes. The implementation of squashing of
prototypes for free functions is future work.

% Exception: Cannot have more than 1 prototype in-class

Chaining functions this way ensures that we do copy all information from the
source AST. Nonetheless, there is a problem with member functions: While we can
have many prototypes for free functions, we must have only one prototype for a
member function.

```c++
void f(); // OK
void f(); // OK

struct X {
  void f(); // OK
  void f(); // ERROR
};
void X::f() {} // OK
```

Thus, prototypes of member functions must be squashed, we cannot just simply
attach a new prototype to the existing in-class prototype. Consider the
following contexts:

```c++
// "to" context
struct X {
  void f(); // D0
};
```

```c++
// "from" context
struct X {
  void f(); // D1
};
void X::f() {} // D2
```

When we import the prototype and the definition of `f` from the "from"
context, then the resulting redecl chain will look like this `D0 -> D2'`,
where `D2'` is the copy of `D2` in the "to" context.

% Redecl chains of other declarations

Generally speaking, when we import declarations (like enums and classes) we do
attach the newly imported declaration to the existing redeclaration chain (if
there is structural equivalency). We do not import, however, the whole
redeclaration chain as we do in case of functions. Up till now, we haven't
found any essential property of forward declarations which is similar to the
case of the virtual flag in a member function prototype. In the future, this
may change, though.

#### Traversal during the Import

The node specific import mechanisms are implemented in
`ASTNodeImporter::VisitNode()` functions, e.g., `VisitFunctionDecl()`.
When we import a declaration then first we import everything which is needed to
call the constructor of that declaration node. Everything which can be set
later is set after the node is created. For example, in case of a
`FunctionDecl` we first import the declaration context in which the function
is declared, then we create the `FunctionDecl` and only then we import the
body of the function. This means there are implicit dependencies between AST
nodes. These dependencies determine the order in which we visit nodes in the
"from" context. As with the regular graph traversal algorithms like DFS, we
keep track which nodes we have already visited in
`ASTImporter::ImportedDecls`. Whenever we create a node then we immediately
add that to the `ImportedDecls`. We must not start the import of any other
declarations before we keep track of the newly created one. This is essential,
otherwise, we would not be able to handle circular dependencies. To enforce
this, we wrap all constructor calls of all AST nodes in
`GetImportedOrCreateDecl()`. This wrapper ensures that all newly created
declarations are immediately marked as imported; also, if a declaration is
already marked as imported then we just return its counterpart in the "to"
context. Consequently, calling a declaration's `::Create()` function directly
would lead to errors, please don't do that!

Even with the use of `GetImportedOrCreateDecl()` there is still a
probability of having an infinite import recursion if things are imported from
each other in wrong way. Imagine that during the import of `A`, the import of
`B` is requested before we could create the node for `A` (the constructor
needs a reference to `B`). And the same could be true for the import of `B`
(`A` is requested to be imported before we could create the node for `B`).
In case of the `templated-described swing` we take
extra attention to break the cyclical dependency: we import and set the
described template only after the `CXXRecordDecl` is created. As a best
practice, before creating the node in the "to" context, avoid importing of
other nodes which are not needed for the constructor of node `A`.

#### Error Handling

Every import function returns with either an `llvm::Error` or an
`llvm::Expected<T>` object. This enforces to check the return value of the
import functions. If there was an error during one import then we return with
that error. (Exception: when we import the members of a class, we collect the
individual errors with each member and we concatenate them in one Error
object.) We cache these errors in cases of declarations. During the next import
call if there is an existing error we just return with that. So, clients of the
library receive an Error object, which they must check.

During import of a specific declaration, it may happen that some AST nodes had
already been created before we recognize an error. In this case, we signal back
the error to the caller, but the "to" context remains polluted with those nodes
which had been created. Ideally, those nodes should not have been created, but
that time we did not know about the error, the error happened later. Since the
AST is immutable (most of the cases we can't remove existing nodes) we choose
to mark these nodes as erroneous.

We cache the errors associated with declarations in the "from" context in
`ASTImporter::ImportDeclErrors` and the ones which are associated with the
"to" context in `ASTImporterSharedState::ImportErrors`. Note that, there may
be several ASTImporter objects which import into the same "to" context but from
different "from" contexts; in this case, they have to share the associated
errors of the "to" context.

When an error happens, that propagates through the call stack, through all the
dependent nodes. However, in case of dependency cycles, this is not enough,
because we strive to mark the erroneous nodes so clients can act upon. In those
cases, we have to keep track of the errors for those nodes which are
intermediate nodes of a cycle.

An **import path** is the list of the AST nodes which we visit during an Import
call. If node `A` depends on node `B` then the path contains an `A->B`
edge. From the call stack of the import functions, we can read the very same
path.

Now imagine the following AST, where the `->` represents dependency in terms
of the import (all nodes are declarations).

```text
A->B->C->D
   `->E
```

We would like to import A.
The import behaves like a DFS, so we will visit the nodes in this order: ABCDE.
During the visitation we will have the following import paths:

```text
A
AB
ABC
ABCD
ABC
AB
ABE
AB
A
```

If during the visit of E there is an error then we set an error for E, then as
the call stack shrinks for B, then for A:

```text
A
AB
ABC
ABCD
ABC
AB
ABE // Error! Set an error to E
AB  // Set an error to B
A   // Set an error to A
```

However, during the import we could import C and D without any error and they
are independent of A,B and E. We must not set up an error for C and D. So, at
the end of the import we have an entry in `ImportDeclErrors` for A,B,E but
not for C,D.

Now, what happens if there is a cycle in the import path? Let's consider this
AST:

```text
A->B->C->A
   `->E
```

During the visitation, we will have the below import paths and if during the
visit of E there is an error then we will set up an error for E,B,A. But what's
up with C?

```text
A
AB
ABC
ABCA
ABC
AB
ABE // Error! Set an error to E
AB  // Set an error to B
A   // Set an error to A
```

This time we know that both B and C are dependent on A. This means we must set
up an error for C too. As the call stack reverses back we get to A and we must
set up an error to all nodes which depend on A (this includes C). But C is no
longer on the import path, it just had been previously. Such a situation can
happen only if during the visitation we had a cycle. If we didn't have any
cycle, then the normal way of passing an Error object through the call stack
could handle the situation. This is why we must track cycles during the import
process for each visited declaration.

#### Lookup Problems

When we import a declaration from the source context then we check whether we
already have a structurally equivalent node with the same name in the "to"
context. If the "from" node is a definition and the found one is also a
definition, then we do not create a new node, instead, we mark the found node
as the imported node. If the found definition and the one we want to import
have the same name but they are structurally in-equivalent, then we have an ODR
violation in case of C++. If the "from" node is not a definition then we add
that to the redeclaration chain of the found node. This behaviour is essential
when we merge ASTs from different translation units which include the same
header file(s). For example, we want to have only one definition for the class
template `std::vector`, even if we included `<vector>` in several
translation units.

To find a structurally equivalent node we can use the regular C/C++ lookup
functions: `DeclContext::noload_lookup()` and
`DeclContext::localUncachedLookup()`. These functions do respect the C/C++
name hiding rules, thus you cannot find certain declarations in a given
declaration context. For instance, unnamed declarations (anonymous structs),
non-first `friend` declarations and template specializations are hidden. This
is a problem, because if we use the regular C/C++ lookup then we create
redundant AST nodes during the merge! Also, having two instances of the same
node could result in false `structural in-equivalencies`
of other nodes which depend on the duplicated node. Because of these reasons,
we created a lookup class which has the sole purpose to register all
declarations, so later they can be looked up by subsequent import requests.
This is the `ASTImporterLookupTable` class. This lookup table should be
shared amongst the different `ASTImporter` instances if they happen to import
to the very same "to" context. This is why we can use the importer specific
lookup only via the `ASTImporterSharedState` class.

##### ExternalASTSource

The `ExternalASTSource` is an abstract interface associated with the
`ASTContext` class. It provides the ability to read the declarations stored
within a declaration context either for iteration or for name lookup. A
declaration context with an external AST source may load its declarations
on-demand. This means that the list of declarations (represented as a linked
list, the head is `DeclContext::FirstDecl`) could be empty. However, member
functions like `DeclContext::lookup()` may initiate a load.

Usually, external sources are associated with precompiled headers. For example,
when we load a class from a PCH then the members are loaded only if we do want
to look up something in the class' context.

In case of LLDB, an implementation of the `ExternalASTSource` interface is
attached to the AST context which is related to the parsed expression. This
implementation of the `ExternalASTSource` interface is realized with the help
of the `ASTImporter` class. This way, LLDB can reuse Clang's parsing
machinery while synthesizing the underlying AST from the debug data (e.g., from
DWARF). From the view of the `ASTImporter` this means both the "to" and the
"from" context may have declaration contexts with external lexical storage. If
a `DeclContext` in the "to" AST context has external lexical storage then we
must take extra attention to work only with the already loaded declarations!
Otherwise, we would end up with an uncontrolled import process. For instance,
if we used the regular `DeclContext::lookup()` to find the existing
declarations in the "to" context then the `lookup()` call itself would
initiate a new import while we are in the middle of importing a declaration!
(By the time we initiate the lookup we haven't registered yet that we already
started to import the node of the "from" context.) This is why we use
`DeclContext::noload_lookup()` instead.

#### Class Template Instantiations

Different translation units may have class template instantiations with the
same template arguments, but with a different set of instantiated
`MethodDecls` and `FieldDecls`. Consider the following files:

```c++
// x.h
template <typename T>
struct X {
    int a{0}; // FieldDecl with InitListExpr
    X(char) : a(3) {}     // (1)
    X(int) {}             // (2)
};

// foo.cpp
void foo() {
    // ClassTemplateSpec with ctor (1): FieldDecl without InitlistExpr
    X<char> xc('c');
}

// bar.cpp
void bar() {
    // ClassTemplateSpec with ctor (2): FieldDecl WITH InitlistExpr
    X<char> xc(1);
}
```

In `foo.cpp` we use the constructor with number `(1)`, which explicitly
initializes the member `a` to `3`, thus the `InitListExpr` `` is not
used here and the AST node is not instantiated. However, in the case of
`bar.cpp` we use the constructor with number `(2)`, which does not
explicitly initialize the `a` member, so the default `InitListExpr` is
needed and thus instantiated. When we merge the AST of `foo.cpp` and
`bar.cpp` we must create an AST node for the class template instantiation of
`X<char>` which has all the required nodes. Therefore, when we find an
existing `ClassTemplateSpecializationDecl` then we merge the fields of the
`ClassTemplateSpecializationDecl` in the "from" context in a way that the
`InitListExpr` is copied if not existent yet. The same merge mechanism should
be done in the cases of instantiated default arguments and exception
specifications of functions.

#### Visibility of Declarations

During import of a global variable with external visibility, the lookup will
find variables (with the same name) but with static visibility (linkage).
Clearly, we cannot put them into the same redeclaration chain. The same is true
the in case of functions. Also, we have to take care of other kinds of
declarations like enums, classes, etc. if they are in anonymous namespaces.
Therefore, we filter the lookup results and consider only those which have the
same visibility as the declaration we currently import.

We consider two declarations in two anonymous namespaces to have the same
visibility only if they are imported from the same AST context.

#### Strategies to Handle Conflicting Names

During the import we lookup existing declarations with the same name. We filter
the lookup results based on their `visibility`. If any of the
found declarations are not structurally equivalent then we bumped to a name
conflict error (ODR violation in C++). In this case, we return with an
`Error` and we set up the `Error` object for the declaration. However, some
clients of the `ASTImporter` may require a different, perhaps less
conservative and more liberal error handling strategy.

E.g., static analysis clients may benefit if the node is created even if there
is a name conflict. During the CTU analysis of certain projects, we recognized
that there are global declarations which collide with declarations from other
translation units, but they are not referenced outside from their translation
unit. These declarations should be in an unnamed namespace ideally. If we treat
these collisions liberally then CTU analysis can find more results. Note, the
feature to be able to choose between name conflict handling strategies is still an
ongoing work.

### The `CFG` class

The `CFG` class is designed to represent a source-level control-flow graph
for a single statement (`Stmt*`). Typically instances of `CFG` are
constructed for function bodies (usually an instance of `CompoundStmt`), but
can also be instantiated to represent the control-flow of any class that
subclasses `Stmt`, which includes simple expressions. Control-flow graphs
are especially useful for performing [flow- or path-sensitive](https://en.wikipedia.org/wiki/Data_flow_analysis#Sensitivities) program
analyses on a given function.

#### Basic Blocks

Concretely, an instance of `CFG` is a collection of basic blocks. Each basic
block is an instance of `CFGBlock`, which simply contains an ordered sequence
of `Stmt*` (each referring to statements in the AST). The ordering of
statements within a block indicates unconditional flow of control from one
statement to the next. `Conditional control-flow` is represented using edges between basic blocks. The
statements within a given `CFGBlock` can be traversed using the
`CFGBlock::*iterator` interface.

A `CFG` object owns the instances of `CFGBlock` within the control-flow
graph it represents. Each `CFGBlock` within a CFG is also uniquely numbered
(accessible via `CFGBlock::getBlockID()`). Currently the number is based on
the ordering the blocks were created, but no assumptions should be made on how
`CFGBlocks` are numbered other than their numbers are unique and that they
are numbered from 0..N-1 (where N is the number of basic blocks in the CFG).

#### Entry and Exit Blocks

Each instance of `CFG` contains two special blocks: an *entry* block
(accessible via `CFG::getEntry()`), which has no incoming edges, and an
*exit* block (accessible via `CFG::getExit()`), which has no outgoing edges.
Neither block contains any statements, and they serve the role of providing a
clear entrance and exit for a body of code such as a function body. The
presence of these empty blocks greatly simplifies the implementation of many
analyses built on top of CFGs.

#### Conditional Control-Flow

Conditional control-flow (such as those induced by if-statements and loops) is
represented as edges between `CFGBlocks`. Because different C language
constructs can induce control-flow, each `CFGBlock` also records an extra
`Stmt*` that represents the *terminator* of the block. A terminator is
simply the statement that caused the control-flow, and is used to identify the
nature of the conditional control-flow between blocks. For example, in the
case of an if-statement, the terminator refers to the `IfStmt` object in the
AST that represented the given branch.

To illustrate, consider the following code example:

```c++
int foo(int x) {
  x = x + 1;
  if (x > 2)
    x++;
  else {
    x += 2;
    x *= 2;
  }

  return x;
}
```

After invoking the parser+semantic analyzer on this code fragment, the AST of
the body of `foo` is referenced by a single `Stmt*`. We can then construct
an instance of `CFG` representing the control-flow graph of this function
body by single call to a static class method:

```c++
Stmt *FooBody = ...
std::unique_ptr<CFG> FooCFG = CFG::buildCFG(FooBody);
```

Along with providing an interface to iterate over its `CFGBlocks`, the
`CFG` class also provides methods that are useful for debugging and
visualizing CFGs. For example, the method `CFG::dump()` dumps a
pretty-printed version of the CFG to standard error. This is especially useful
when one is using a debugger such as gdb. For example, here is the output of
`FooCFG->dump()`:

```text
[ B5 (ENTRY) ]
   Predecessors (0):
   Successors (1): B4

[ B4 ]
   1: x = x + 1
   2: (x > 2)
   T: if [B4.2]
   Predecessors (1): B5
   Successors (2): B3 B2

[ B3 ]
   1: x++
   Predecessors (1): B4
   Successors (1): B1

[ B2 ]
   1: x += 2
   2: x *= 2
   Predecessors (1): B4
   Successors (1): B1

[ B1 ]
   1: return x;
   Predecessors (2): B2 B3
   Successors (1): B0

[ B0 (EXIT) ]
   Predecessors (1): B1
   Successors (0):
```

For each block, the pretty-printed output displays for each block the number of
*predecessor* blocks (blocks that have outgoing control-flow to the given
block) and *successor* blocks (blocks that have control-flow that have incoming
control-flow from the given block). We can also clearly see the special entry
and exit blocks at the beginning and end of the pretty-printed output. For the
entry block (block B5), the number of predecessor blocks is 0, while for the
exit block (block B0) the number of successor blocks is 0.

The most interesting block here is B4, whose outgoing control-flow represents
the branching caused by the sole if-statement in `foo`. Of particular
interest is the second statement in the block, `(x > 2)`, and the terminator,
printed as `if [B4.2]`. The second statement represents the evaluation of
the condition of the if-statement, which occurs before the actual branching of
control-flow. Within the `CFGBlock` for B4, the `Stmt*` for the second
statement refers to the actual expression in the AST for `(x > 2)`. Thus
pointers to subclasses of `Expr` can appear in the list of statements in a
block, and not just subclasses of `Stmt` that refer to proper C statements.

The terminator of block B4 is a pointer to the `IfStmt` object in the AST.
The pretty-printer outputs `if [B4.2]` because the condition expression of
the if-statement has an actual place in the basic block, and thus the
terminator is essentially *referring* to the expression that is the second
statement of block B4 (i.e., B4.2). In this manner, conditions for
control-flow (which also includes conditions for loops and switch statements)
are hoisted into the actual basic block.

#### Implicit Control-Flow

A key design principle of the `CFG` class was to not require any
transformations to the AST in order to represent control-flow.  Thus the `CFG`
does not perform any "lowering" of the statements in an AST: loops are not
transformed into guarded gotos, short-circuit operations are not converted to a
set of if-statements, and so on.

### Constant Folding in the Clang AST

There are several places where constants and constant folding matter a lot to
the Clang front-end. First, in general, we prefer the AST to retain the source
code as close to how the user wrote it as possible. This means that if they
wrote "`5+4`", we want to keep the addition and two constants in the AST, we
don't want to fold to "`9`". This means that constant folding in various
ways turns into a tree walk that needs to handle the various cases.

However, there are places in both C and C++ that require constants to be
folded. For example, the C standard defines what an "integer constant
expression" (i-c-e) is with very precise and specific requirements. The
language then requires i-c-e's in a lot of places (for example, the size of a
bitfield, the value for a case statement, etc). For these, we have to be able
to constant fold the constants, to do semantic checks (e.g., verify bitfield
size is non-negative and that case statements aren't duplicated). We aim for
Clang to be very pedantic about this, diagnosing cases when the code does not
use an i-c-e where one is required, but accepting the code unless running with
`-pedantic-errors`.

Things get a little bit more tricky when it comes to compatibility with
real-world source code. Specifically, GCC has historically accepted a huge
superset of expressions as i-c-e's, and a lot of real world code depends on
this unfortunate accident of history (including, e.g., the glibc system
headers). GCC accepts anything its "fold" optimizer is capable of reducing to
an integer constant, which means that the definition of what it accepts changes
as its optimizer does. One example is that GCC accepts things like "`case
X-X:`" even when `X` is a variable, because it can fold this to 0.

Another issue are how constants interact with the extensions we support, such
as `__builtin_constant_p`, `__builtin_inf`, `__extension__` and many
others. C99 obviously does not specify the semantics of any of these
extensions, and the definition of i-c-e does not include them. However, these
extensions are often used in real code, and we have to have a way to reason
about them.

Finally, this is not just a problem for semantic analysis. The code generator
and other clients have to be able to fold constants (e.g., to initialize global
variables) and have to handle a superset of what C99 allows. Further, these
clients can benefit from extended information. For example, we know that
"`foo() || 1`" always evaluates to `true`, but we can't replace the
expression with `true` because it has side effects.

#### Implementation Approach

After trying several different approaches, we've finally converged on a design
(Note, at the time of this writing, not all of this has been implemented,
consider this a design goal!). Our basic approach is to define a single
recursive evaluation method (`Expr::Evaluate`), which is implemented
in `AST/ExprConstant.cpp`. Given an expression with "scalar" type (integer,
fp, complex, or pointer) this method returns the following information:

- Whether the expression is an integer constant expression, a general constant
  that was folded but has no side effects, a general constant that was folded
  but that does have side effects, or an uncomputable/unfoldable value.
- If the expression was computable in any way, this method returns the
  `APValue` for the result of the expression.
- If the expression is not evaluatable at all, this method returns information
  on one of the problems with the expression. This includes a
  `SourceLocation` for where the problem is, and a diagnostic ID that explains
  the problem. The diagnostic should have `ERROR` type.
- If the expression is not an integer constant expression, this method returns
  information on one of the problems with the expression. This includes a
  `SourceLocation` for where the problem is, and a diagnostic ID that
  explains the problem. The diagnostic should have `EXTENSION` type.

This information gives various clients the flexibility that they want, and we
will eventually have some helper methods for various extensions. For example,
`Sema` should have a `Sema::VerifyIntegerConstantExpression` method, which
calls `Evaluate` on the expression. If the expression is not foldable, the
error is emitted, and it would return `true`. If the expression is not an
i-c-e, the `EXTENSION` diagnostic is emitted. Finally it would return
`false` to indicate that the AST is OK.

Other clients can use the information in other ways, for example, codegen can
just use expressions that are foldable in any way.

#### Extensions

This section describes how some of the various extensions Clang supports
interacts with constant evaluation:

- `__extension__`: The expression form of this extension causes any
  evaluatable subexpression to be accepted as an integer constant expression.
- `__builtin_constant_p`: This returns true (as an integer constant
  expression) if the operand evaluates to either a numeric value (that is, not
  a pointer cast to integral type) of integral, enumeration, floating or
  complex type, or if it evaluates to the address of the first character of a
  string literal (possibly cast to some other type). As a special case, if
  `__builtin_constant_p` is the (potentially parenthesized) condition of a
  conditional operator expression ("`?:`"), only the true side of the
  conditional operator is considered, and it is evaluated with full constant
  folding.
- `__builtin_choose_expr`: The condition is required to be an integer
  constant expression, but we accept any constant as an "extension of an
  extension". This only evaluates one operand depending on which way the
  condition evaluates.
- `__builtin_classify_type`: This always returns an integer constant
  expression.
- `__builtin_inf, nan, ...`: These are treated just like a floating-point
  literal.
- `__builtin_abs, copysign, ...`: These are constant folded as general
  constant expressions.
- `__builtin_strlen` and `strlen`: These are constant folded as integer
  constant expressions if the argument is a string literal.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/InternalsManual.html. Licence: Apache-2.0 with LLVM exceptions.
