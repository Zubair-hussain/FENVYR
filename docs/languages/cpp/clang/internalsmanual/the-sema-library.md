# "Clang" CFE Internals Manual: The Sema Library

This library is called by the `Parser library` during parsing to
do semantic analysis of the input. For valid programs, Sema builds an AST for
parsed constructs.

### Concept Satisfaction Checking and Subsumption

As per the C++ standard, constraints are [normalized](https://eel.is/c++draft/temp.constr.normal)
and the normal form is used both for subsumption, and constraint checking.
Both depend on a parameter mapping that substitutes lazily. In particular,
we should not substitute in unused arguments.

Clang follows the order of operations prescribed by the standard.

Normalization happens prior to satisfaction and subsumption
and is handled by `NormalizedConstraint`.

Clang preserves in the normalized form intermediate concept-ids
(`ConceptIdConstraint`) This is used for diagnostics only and no substitution
happens in a ConceptIdConstraint if its expression is satisfied.

The normal form of each associated constraint expression is cached in
`Sema::NormalizedConstraintExprCache`, so that it is only computed once even if
several declarations share it (e.g. members of class template specializations).

A `NormalizedConstraint` is a recursive data structure, where each node
contains a parameter mapping, represented by the indexes of all parameter
being used.

Checking satisfaction is done by `ConstraintSatisfactionChecker`, recursively
walking `NormalizedConstraint`. At each level, we substitute the outermost
level of the template arguments referenced in the parameter mapping of a
normalized expression (`MultiLevelTemplateArgumentList`).

For the following example,

```c++
template <typename T>
concept A = __is_same(T, int);

template <typename U>
concept B = A<U> && __is_same(U, int);
```

The normal form of B is

```c++
   __is_same(T, int) /*T->U, innermost level*/
&& __is_same(U, int) {U->U} /*T->U, outermost level*/
```

After substitution in the mapping, we substitute in the constraint expression
using that copy of the `MultiLevelTemplateArgumentList`, and then evaluate it.

Because this is expensive, it is cached in
`UnsubstitutedConstraintSatisfactionCache`. Also we will cache the instantiation
result of parameter mappings to avoid unnecessary semantic checking.

Any error during satisfaction is recorded in `ConstraintSatisfaction`.
for nested requirements, `ConstraintSatisfaction` is stored (including
diagnostics) in the AST, which is something we might want to improve.

When an atomic constraint is not satisfied, we try to substitute into any
enclosing concept-id using the same mechanism described above, for
diagnostics purpose, and inject that in the `ConstraintSatisfaction`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/InternalsManual.html. Licence: Apache-2.0 with LLVM exceptions.
