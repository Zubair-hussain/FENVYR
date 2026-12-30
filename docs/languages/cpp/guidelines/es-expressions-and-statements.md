# ES: Expressions and statements

Expressions and statements are the lowest and most direct way of expressing actions and computation. Declarations in local scopes are statements.

For naming, commenting, and indentation rules, see [NL: Naming and layout](#s-naming).

General rules:

* [ES.1: Prefer the standard library to other libraries and to "handcrafted code"](#res-lib)
* [ES.2: Prefer suitable abstractions to direct use of language features](#res-abstr)
* [ES.3: Don't repeat yourself, avoid redundant code](#res-dry)

Declaration rules:

* [ES.5: Keep scopes small](#res-scope)
* [ES.6: Declare names in for-statement initializers and conditions to limit scope](#res-cond)
* [ES.7: Keep common and local names short, and keep uncommon and non-local names longer](#res-name-length)
* [ES.8: Avoid similar-looking names](#res-name-similar)
* [ES.9: Avoid `ALL_CAPS` names](#res-not-caps)
* [ES.10: Declare one name (only) per declaration](#res-name-one)
* [ES.11: Use `auto` to avoid redundant repetition of type names](#res-auto)
* [ES.12: Do not reuse names in nested scopes](#res-reuse)
* [ES.20: Always initialize an object](#res-always)
* [ES.21: Don't introduce a variable (or constant) before you need to use it](#res-introduce)
* [ES.22: Don't declare a variable until you have a value to initialize it with](#res-init)
* [ES.23: Prefer the `{}`-initializer syntax](#res-list)
* [ES.24: Use a `unique_ptr<T>` to hold pointers](#res-unique)
* [ES.25: Declare an object `const` or `constexpr` unless you want to modify its value later on](#res-const)
* [ES.26: Don't use a variable for two unrelated purposes](#res-recycle)
* [ES.27: Use `std::array` or `stack_array` for arrays on the stack](#res-stack)
* [ES.28: Use lambdas for complex initialization, especially of `const` variables](#res-lambda-init)
* [ES.30: Don't use macros for program text manipulation](#res-macros)
* [ES.31: Don't use macros for constants or "functions"](#res-macros2)
* [ES.32: Use `ALL_CAPS` for all macro names](#res-all_caps)
* [ES.33: If you must use macros, give them unique names](#res-macros3)
* [ES.34: Don't define a (C-style) variadic function](#res-ellipses)

Expression rules:

* [ES.40: Avoid complicated expressions](#res-complicated)
* [ES.41: If in doubt about operator precedence, parenthesize](#res-parens)
* [ES.42: Keep use of pointers simple and straightforward](#res-ptr)
* [ES.43: Avoid expressions with undefined order of evaluation](#res-order)
* [ES.44: Don't depend on order of evaluation of function arguments](#res-order-fct)
* [ES.45: Avoid "magic constants"; use symbolic constants](#res-magic)
* [ES.46: Avoid narrowing conversions](#res-narrowing)
* [ES.47: Use `nullptr` rather than `0` or `NULL`](#res-nullptr)
* [ES.48: Avoid casts](#res-casts)
* [ES.49: If you must use a cast, use a named cast](#res-casts-named)
* [ES.50: Don't cast away `const`](#res-casts-const)
* [ES.55: Avoid the need for range checking](#res-range-checking)
* [ES.56: Write `std::move()` only when you need to explicitly move an object to another scope](#res-move)
* [ES.60: Avoid `new` and `delete` outside resource management functions](#res-new)
* [ES.61: Delete arrays using `delete[]` and non-arrays using `delete`](#res-del)
* [ES.62: Don't compare pointers into different arrays](#res-arr2)
* [ES.63: Don't slice](#res-slice)
* [ES.64: Use the `T{e}`notation for construction](#res-construct)
* [ES.65: Don't dereference an invalid pointer](#res-deref)

Statement rules:

* [ES.70: Prefer a `switch`-statement to an `if`-statement when there is a choice](#res-switch-if)
* [ES.71: Prefer a range-`for`-statement to a `for`-statement when there is a choice](#res-for-range)
* [ES.72: Prefer a `for`-statement to a `while`-statement when there is an obvious loop variable](#res-for-while)
* [ES.73: Prefer a `while`-statement to a `for`-statement when there is no obvious loop variable](#res-while-for)
* [ES.74: Prefer to declare a loop variable in the initializer part of a `for`-statement](#res-for-init)
* [ES.75: Avoid `do`-statements](#res-do)
* [ES.76: Avoid `goto`](#res-goto)
* [ES.77: Minimize the use of `break` and `continue` in loops](#res-continue)
* [ES.78: Don't rely on implicit fallthrough in `switch` statements](#res-break)
* [ES.79: Use `default` to handle common cases (only)](#res-default)
* [ES.84: Don't try to declare a local variable with no name](#res-noname)
* [ES.85: Make empty statements visible](#res-empty)
* [ES.86: Avoid modifying loop control variables inside the body of raw for-loops](#res-loop-counter)
* [ES.87: Don't add redundant `==` or `!=` to conditions](#res-if)

Arithmetic rules:

* [ES.100: Don't mix signed and unsigned arithmetic](#res-mix)
* [ES.101: Use unsigned types for bit manipulation](#res-unsigned)
* [ES.102: Use signed types for arithmetic](#res-signed)
* [ES.103: Don't overflow](#res-overflow)
* [ES.104: Don't underflow](#res-underflow)
* [ES.105: Don't divide by integer zero](#res-zero)
* [ES.106: Don't try to avoid negative values by using `unsigned`](#res-nonnegative)
* [ES.107: Don't use `unsigned` for subscripts, prefer `gsl::index`](#res-subscripts)

---
Source: C++ Core Guidelines by Bjarne Stroustrup, Herb Sutter and contributors, https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines. Licence: their own MIT-style licence, in docs/languages/licences.
