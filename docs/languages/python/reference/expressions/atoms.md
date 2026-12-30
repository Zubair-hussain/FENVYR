# Expressions: Atoms

Atoms are the most basic elements of expressions.
The simplest atoms are `builtin constants`,
`names` and `literals`.
More complex atoms are enclosed in paired delimiters:

- `()` (parentheses): `groups`,
  `tuple displays`,
  `yield atoms`, and
  `generator expressions`;
- `[]` (square brackets): `list displays`;
- `{}` (curly braces): `dictionary` and `set` displays.

Formally, the syntax for atoms is:

   :group: python-grammar

   atom:
      | `builtin_constant`
      | `identifier`
      | `literal`
      | `parenthesized_enclosure`
      | `bracketed_enclosure`
      | `braced_enclosure`
   parenthesized_enclosure:
      | `group`
      | `tuple`
      | `yield_atom`
      | `generator_expression`
   bracketed_enclosure:
      | `listcomp`
      | `list`
   braced_enclosure:
      | `dictcomp`
      | `dict`
      | `setcomp`
      | `set`

### Built-in constants

The keywords `True`, `False`, and `None` name
`built-in constants`.
The token `...` names the `Ellipsis` constant.

Evaluation of these atoms yields the corresponding value.

**Note:**

   Several more built-in constants are available as global variables,
   but only the ones mentioned here are `keywords`.
   In particular, these names cannot be reassigned or used as attributes:

```python
>>> False = 123
  File "<input>", line 1
   False = 123
   ^^^^^
SyntaxError: cannot assign to False
```

Formally, the syntax for built-in constants is:

   :group: python-grammar

   builtin_constant: 'True' | 'False' | 'None' | '...'

### Identifiers (Names)

An identifier occurring as an atom is a name.  See section `identifiers`
for lexical definition and section `naming` for documentation of naming and
binding.

When the name is bound to an object, evaluation of the atom yields that object.
When a name is not bound, an attempt to evaluate it raises a `NameError`
exception.

#### Private name mangling

When an identifier that textually occurs in a class definition begins with two
or more underscore characters and does not end in two or more underscores, it
is considered a `private name` of that class.

**See also:**

   The `class specifications`.

More precisely, private names are transformed to a longer form before code is
generated for them.  If the transformed name is longer than 255 characters,
implementation-defined truncation may happen.

The transformation is independent of the syntactical context in which the
identifier is used but only the following private identifiers are mangled:

- Any name used as the name of a variable that is assigned or read or any
  name of an attribute being accessed.

  The `definition.__name__` attribute of nested functions, classes, and
  type aliases is however not mangled.

- The name of imported modules, e.g., `__spam` in `import __spam`.
  If the module is part of a package (i.e., its name contains a dot),
  the name is *not* mangled, e.g., the `__foo` in `import __foo.bar`
  is not mangled.

- The name of an imported member, e.g., `__f` in `from spam import __f`.

The transformation rule is defined as follows:

- The class name, with leading underscores removed and a single leading
  underscore inserted, is inserted in front of the identifier, e.g., the
  identifier `__spam` occurring in a class named `Foo`, `_Foo` or
  `__Foo` is transformed to `_Foo__spam`.

- If the class name consists only of underscores, the transformation is the
  identity, e.g., the identifier `__spam occurring in a class named
  or ` is left as is.

### Literals

A `literal` is a textual representation of a value.
Python supports numeric, string and bytes literals.
`Format strings` and `template strings`
are treated as string literals.

Numeric literals consist of a single `NUMBER`
token, which names an integer, floating-point number, or an imaginary number.
See the `numbers` section in Lexical analysis documentation for details.

String and bytes literals may consist of several tokens.
See section `string-concatenation` for details.

Note that negative and complex numbers, like `-3` or `3+4.2j`,
are syntactically not literals, but `unary` or
`binary` arithmetic operations involving the `-` or `+`
operator.

Evaluation of a literal yields an object of the given type
(`int`, `float`, `complex`, `str`,
`bytes`, or `string.templatelib.Template`) with the given value.
The value may be approximated in the case of floating-point
and imaginary literals.

The formal grammar for literals is:

   :group: python-grammar

   literal: `strings` | `NUMBER`

#### Literals and object identity

All literals correspond to immutable data types, and hence the object's identity
is less important than its value.  Multiple evaluations of literals with the
same value (either the same occurrence in the program text or a different
occurrence) may obtain the same object or a different object with the same
value.

**Admonition:** CPython implementation detail

   For example, in CPython, *small* integers with the same value evaluate
   to the same object:

```python
>>> x = 7
>>> y = 7
>>> x is y
True
```

   However, large integers evaluate to different objects:

```python
>>> x = 123456789
>>> y = 123456789
>>> x is y
False
```

   This behavior may change in future versions of CPython.
   In particular, the boundary between "small" and "large" integers has
   already changed in the past.

   CPython will emit a `SyntaxWarning` when you compare literals
   using `is`:

```python
>>> x = 7
>>> x is 7
<input>:1: SyntaxWarning: "is" with 'int' literal. Did you mean "=="?
True
```

   See `faq-identity-with-is` for more information.

`Template strings` are immutable but may reference mutable
objects as `string.templatelib.Interpolation` values.
For the purposes of this section, two t-strings have the "same value" if
both their structure and the *identity* of the values match.

**CPython detail:**

   Currently, each evaluation of a template string results in
   a different object.

#### String literal concatenation

Multiple adjacent string or bytes literals, possibly
using different quoting conventions, are allowed, and their meaning is the same
as their concatenation:

```python
>>> "hello" 'world'
"helloworld"
```

This feature is defined at the syntactical level, so it only works with literals.
To concatenate string expressions at run time, the '+' operator may be used:

```python
>>> greeting = "Hello"
>>> space = " "
>>> name = "Blaise"
>>> print(greeting + space + name)   # not: print(greeting space name)
Hello Blaise
```

Literal concatenation can freely mix raw strings, triple-quoted strings,
and formatted string literals.
For example:

```python
>>> "Hello" r', ' f"{name}!"
"Hello, Blaise!"
```

This feature can be used to reduce the number of backslashes
needed, to split long strings conveniently across long lines, or even to add
comments to parts of strings. For example:

```python
re.compile("[A-Za-z_]"       # letter or underscore
           "[A-Za-z0-9_]*"   # letter, digit or underscore
          )
```

However, bytes literals may only be combined with other byte literals;
not with string literals of any kind.
Also, template string literals may only be combined with other template
string literals:

```python
>>> t"Hello" t"{name}!"
Template(strings=('Hello', '!'), interpolations=(...))
```

Formally:

   :group: python-grammar

   strings: (`STRING` | `fstring`)+ | `tstring`+

### Parenthesized groups

A `parenthesized group` is an expression enclosed in parentheses.
The group evaluates to the same value as the expression inside.

Groups are used to override or clarify
`operator precedence`,
in the same way as in math notation.
For example:

```python
>>> 3 << 2 | 4
12
>>> 3 << (2 | 4)   # Override precedence of the | (bitwise OR)
192
>>> (3 << 2) | 4   # Same as without parentheses (but more clear)
12
```

Note that not everything in parentheses is a *group*.
Specifically, a parenthesized group must include exactly one expression,
and cannot end with a comma.
See `tuple displays` and
`generator expressions` for other parenthesized forms.

Formally, the syntax for groups is:

   :group: python-grammar

   group: '(' `assignment_expression` ')'

### Container displays

For constructing builtin containers (lists, sets, tuples or dictionaries),
Python provides special syntax called `displays`.
There are subtle differences between the four kinds of displays,
detailed in the following sections.
All displays, however, consist of comma-separated items enclosed in paired
delimiters.

For example, a *list display* is a series of expressions enclosed in
square brackets:

```python
>>> ["one", "two", "three"]
['one', 'two', 'three']
>>> [1 + 2, 2 + 3]
[3, 5]
```

In list, tuple and dictionary (but not set) displays, the series may be empty:

```python
>>> []  # empty list
[]
>>> ()  # empty tuple
()
>>> {}  # empty dictionary
{}
```

If the series is not empty, the items may be followed by an additional comma,
which has no effect:

```python
>>> ["one", "two", "three",]  # note comma after "three"
['one', 'two', 'three']
```

**Note:**

   The trailing comma is often used for displays that span multiple lines
   (using `implicit line joining`),
   so when a future programmer adds a new entry at the end, they do not
   need to modify an existing line:

```python
>>> [
...     'one',
...     'two',
...     'three',
... ]
['one', 'two', 'three']
```

At runtime, when a display is evaluated, the listed items are evaluated from
left to right and placed into a new container of the appropriate type.

For tuple, list and set (but not dict) displays, any item in the display may
be prefixed with an asterisk (`*`).
This denotes `iterable unpacking`.
At runtime, the asterisk-prefixed expression must evaluate to an iterable,
whose contents are inserted into the container at the location of
the unpacking. For example:

```python
>>> numbers = (1, 2)
>>> [*numbers, 'word', *numbers]
[1, 2, 'word', 1, 2]
```

Dictionary displays use a similar mechanism called
*dictionary unpacking*, denoted with a double
asterisk (`**`).
See `dict` for details.

A more advanced form of displays are `comprehensions`, where items are
computed via a set of looping and filtering instructions.
See the `comprehensions` section for details.

New in version 3.5
   Iterable and dictionary unpacking in displays, originally proposed
   by `448`.

#### List displays

A `list display` is a possibly empty series of expressions enclosed in
square brackets. For example:

```python
>>> ["one", "two", "three"]
['one', 'two', 'three']
>>> ["one"]  # One-element list
['one']
>>> []       # empty list
[]
```

See `displays` for general information on displays.

The formal grammar for list displays is:

   :group: python-grammar

   list: '[' [`flexible_expression_list`] ']'

#### Set displays

A `set display` is a *non-empty* series of expressions enclosed in
curly braces. For example:

```python
>>> {"one", "two", "three"}
{'one', 'three', 'two'}
>>> {"one"}  # One-element set
{'one'}
```

See `displays` for general information on displays.

There is no special syntax for the empty set.
The `{}` literal is a `dictionary display` that constructs an
empty dictionary.
Call `set()` with no arguments to get an empty set.

The formal grammar for set displays is:

   :group: python-grammar

   set: '{' `flexible_expression_list` '}'

#### Tuple displays

A `tuple display` is a series of expressions enclosed in
parentheses. For example:

```python
>>> (1, 2)
(1, 2)
>>> ()  # an empty tuple
()
```

See `displays` for general information on displays.

To avoid ambiguity, if a tuple display has exactly one element,
it requires a trailing comma.
Without it, you get a `parenthesized group`:

```python
>>> ('single',)  # single-element tuple
('single',)
>>> ('single')   # no comma: single string
'single'
```

To put it in other words, a tuple display is a parenthesized list of either:

- two or more comma-separated expressions, or
- zero or more expressions, each followed by a comma.

Since tuples are immutable, `object identity rules for literals`
also apply to tuples: at runtime, two occurrences of tuples with the same
values may or may not yield the same object.

**Note:**

   Python's syntax also includes `expression lists`,
   where a comma-separated list of expressions is *not* enclosed in parentheses
   but evaluates to tuple.

   In other words, when it comes to tuple syntax, the comma is more important
   that the use of parentheses.
   Only the empty tuple is spelled without a comma.

The formal grammar for tuple displays is:

   :group: python-grammar

   tuple:
      | '(' `flexible_expression` (',' `flexible_expression`)+ [','] ')'
      | '(' `flexible_expression` ',' ')'
      | '(' ')'

#### Dictionary displays

A `dictionary display` is a possibly empty series of `dict items`
enclosed in curly braces.
Each dict item is a colon-separated pair of expressions: the `key`
and its associated `value`.
For example:

```python
>>> {1: 'one', 2: 'two'}
{1: 'one', 2: 'two'}
```

At runtime, when a dictionary comprehension is evaluated, the expressions
are evaluated from left to right.
Each key object is used as a key into the dictionary to store the
corresponding value.
This means that you can specify the same key multiple times in the
comprehension, and the final dictionary's value for a given key will be the
last one given.
For example:

```python
>>> {
...     1: 'this will be overridden',
...     2: 'two',
...     1: 'also overridden',
...     1: 'one',
... }
{1: 'one', 2: 'two'}
```

Instead of a key-value pair, a dict item may be an expression prefixed by
a double asterisk `**`. This denotes `dictionary unpacking`.
At runtime, the expression must evaluate to a `mapping`;
each item of the mapping is added to the new dictionary.
As with key-value pairs, later values replace values already set by
earlier items and unpackings.
This may be used to override a set of defaults:

```python
>>> defaults = {'color': 'blue', 'count': 8}
>>> overrides = {'color': 'yellow'}
>>> {**defaults, **overrides}
{'color': 'yellow', 'count': 8}
```

New in version 3.5
   Unpacking into dictionary displays, originally proposed by `448`.

The formal grammar for dict displays is:

   :group: python-grammar

   dict:                   '{' [`double_starred_kvpairs`] '}'
   double_starred_kvpairs: ','.`double_starred_kvpair`+ [',']
   double_starred_kvpair:  '**' `or_expr` | `kvpair`
   kvpair:                 `expression` ':' `expression`

### Comprehensions

List, set and dictionary `comprehensions` are a form of
`container displays` where items are computed via a set of
looping and filtering instructions rather than listed explicitly.

In its simplest form, a comprehension consists of a single expression
followed by a `for` clause.
The `for` clause has the same syntax as the header of a
`for statement`, without a trailing colon.

For example, a list of the first ten squares is:

```python
>>> [x**2 for x in range(10)]
[0, 1, 4, 9, 16, 25, 36, 49, 64, 81]
```

At run time, a list comprehension creates a new list.
The expression after `in` must evaluate to an `iterable`.
For each element of this iterable, the element is bound to the `for`
clause's target as in a `for` statement, then the expression
before `for` is evaluated with the target in scope and the result
is added to the new list.
Thus, the example above is roughly equivalent to defining and calling
the following function:

```python
def make_list_of_squares(iterable):
    result = []
    for x in iterable:
        result.append(x**2)
    return result

make_list_of_squares(range(10))
```

Set comprehensions work similarly.
For example, here is a set of lowercase letters:

```python
>>> {x.lower() for x in ['a', 'A', 'b', 'C']}
{'c', 'a', 'b'}
```

At run time, this corresponds roughly to calling this function:

```python
def make_lowercase_set(iterable):
    result = set()
    for x in iterable:
        result.add(x.lower())
    return result

make_lowercase_set(['a', 'A', 'b', 'C'])
```

Dictionary comprehensions start with a colon-separated key-value pair instead
of an expression. For example:

```python
>>> {func.__name__: func for func in [print, hex, any]}
{'print': <built-in function print>,
 'hex': <built-in function hex>,
 'any': <built-in function any>}
```

At run time, this corresponds roughly to:

```python
def make_dict_mapping_names_to_functions(iterable):
    result = {}
    for func in iterable:
        result[func.__name__] = func
    return result

make_dict_mapping_names_to_functions([print, hex, any])
```

As in other kinds of dictionary displays, the same key may be specified
multiple times.
Earlier values are overwritten by ones that are evaluated later.

There are no *tuple comprehensions*.
A similar syntax is instead used for `generator expressions`,
from which you can construct a tuple like this:

```python
>>> tuple(x**2 for x in range(10))
(0, 1, 4, 9, 16, 25, 36, 49, 64, 81)
```

Changed in version 3.8
   Prior to Python 3.8, in dict comprehensions, the evaluation order of key
   and value was not well-defined.  In CPython, the value was evaluated before
   the key.  Starting with 3.8, the key is evaluated before the value, as
   proposed by `572`.

#### Filtering in comprehensions

The `for` clause may be followed by an `if` clause
with an expression.

For example, a list of names from the `math` module
that start with `f` is:

```python
>>> [name for name in vars(math) if name.startswith('f')]
['fabs', 'factorial', 'floor', 'fma', 'fmod', 'frexp', 'fsum']
```

At run time, the expression after `if` is evaluated before
each element is added to the resulting container, and if it is false,
the element is skipped.
Thus, the above example roughly corresponds to defining and calling the
following function:

```python
def get_math_f_names(iterable):
    result = []
    for name in iterable:
        if name.startswith('f'):
           result.append(name)
    return result

get_math_f_names(vars(math))
```

Filtering is a special case of more complex comprehensions.
See the next section for a more formal description.

#### Complex comprehensions

Generally, a comprehension's initial `for` clause may be followed by
zero or more additional `for` or `if` clauses.
For example, here is a list of names exposed by two Python modules,
filtered to only include names that start with `a`:

```python
>>> import array
>>> import math
>>> [
...     name
...     for module in [array, math]
...     for name in vars(module)
...     if name.startswith('a')
... ]
['array', 'acos', 'acosh', 'asin', 'asinh', 'atan', 'atan2', 'atanh']
```

At run time, this roughly corresponds to defining and calling:

```python
def get_a_names(iterable):
    result = []
    for module in iterable:
        for name in vars(module):
            if name.startswith('a'):
                result.append(name)
    return result

get_a_names([array, math])
```

The elements of the new container are those that would be produced by
considering each of the `for` or `if` clauses a block,
nesting from left to right, and evaluating the expression to produce an
element (or dictionary entry) each time the innermost block is reached.

Aside from the iterable expression in the leftmost `for` clause,
the comprehension is executed in a separate implicitly nested scope.
This ensures that names assigned to in the target list don't "leak" into
the enclosing scope.
For example:

```python
>>> x = 'old value'
>>> [x**2 for x in range(10)]  # this `x` is local to the comprehension
>>> x
'old value'
```

The iterable expression in the leftmost `for` clause is evaluated
directly in the enclosing scope and then passed as an argument to the implicitly
nested scope.

Subsequent `for` clauses and any filter condition in the
leftmost `for` clause cannot be evaluated in the enclosing scope as
they may depend on the values obtained from the leftmost iterable.

To ensure the comprehension always results in a container of the appropriate
type, `yield` and `yield from` expressions are prohibited in the implicitly
nested scope.

`Assignment expressions` are not allowed
inside comprehension iterable expressions (that is, the expressions after
the `in` keyword), nor anywhere within comprehensions that
appear directly in a class definition or an
`annotation scope`.

Changed in version 3.8
   `yield` and `yield from` prohibited in the implicitly nested scope.

#### Unpacking in comprehensions

If the expression of a list or set comprehension is starred, the result will
be `unpacked` to produce
zero or more elements.

This is often used for "flattening" lists, for example:

```python
>>> students = ['Petr', 'Blaise', 'Jarka']
>>> teachers = ['Salim', 'Bartosz']
>>> lists_of_people = [students, teachers]
>>> [*people for people in lists_of_people]
['Petr', 'Blaise', 'Jarka', 'Salim', 'Bartosz']
```

At run time, this comprehension roughly corresponds to:

```python
def flatten_names(lists_of_people):
    result = []
    for people in lists_of_people:
        result.extend(people)
    return result
```

In dict comprehensions, a double-starred expression will be evaluated and
then unpacked using `dictionary unpacking`,
inserting zero or more key/value pairs into the new dictionary.
As in other kinds of dictionary displays, if the same key is specified
multiple times, the associated value in the resulting dictionary
will be the last one specified.

For example:

```python
>>> system_defaults = {'color': 'blue', 'count': 8}
>>> user_defaults = {'color': 'yellow'}
>>> overrides = {'count': 5}

>>> configuration_sets = [system_defaults, user_defaults, overrides]

>>> {**d for d in configuration_sets}
{'color': 'yellow', 'count': 5}
```

New in version 3.15

   Unpacking in comprehensions using the `*` and `**` operators
   was introduced in `798`.

#### Asynchronous comprehensions

In an `async def` function, an `async for`
clause may be used to iterate over a `asynchronous iterator`.
A comprehension in an `async def` function may consist of either a
`for` or `async for` clause following the leading
expression, may contain additional `for` or `async for`
clauses, and may also use `await` expressions.

If a comprehension contains `async for` clauses, or if it contains
`await` expressions or other asynchronous comprehensions anywhere except
the iterable expression in the leftmost `for` clause, it is called an
`asynchronous comprehension`. An asynchronous comprehension may suspend the
execution of the coroutine function in which it appears.

New in version 3.6

   Asynchronous comprehensions were introduced in `530`.

Changed in version 3.11
   Asynchronous comprehensions are now allowed inside comprehensions in
   asynchronous functions. Outer comprehensions implicitly become
   asynchronous.

#### Formal grammar for comprehensions

The formal grammar for comprehensions is:

   :group: python-grammar

   listcomp:      '[' `comprehension` ']'
   setcomp:       '{' `comprehension` '}'
   comprehension: `flexible_expression` `for_if_clause`+

   dictcomp:
       | '{' `kvpair` `for_if_clause`+ '}'
       | '{' '**' `expression` `for_if_clause`+ '}'

   for_if_clause:
       | ['async'] 'for' `target_list` 'in' `or_test` ('if' `or_test`)*

### Generator expressions

The syntax for `generator expressions` is the same as for
list `comprehensions`, except that they are enclosed in
parentheses instead of brackets.
For example:

```python
>>> iterator = (x ** 2 for x in range(10))
>>> iterator
<generator object <genexpr> at ...>
```

At runtime, a generator expression evaluates to a `generator iterator`
which yields the same values as the corresponding list comprehension:

```python
>>> list(iterator)
[0, 1, 4, 9, 16, 25, 36, 49, 64, 81]
```

Thus, the example above is roughly equivalent to defining and calling
the following `generator function`:

```python
def make_generator_of_squares(iterator):
    for x in iterator:
        yield x ** 2

make_generator_of_squares(iter(range(10)))
```

The enclosing parentheses can be omitted in calls when the generator
expression is the only positional argument and there are no keyword
arguments.
See the `Calls section` for details.
For example:

```python
# The parentheses after `sum` are part of the call syntax:
>>> sum(x ** 2 for x in range(10))
285

# The generator needs its own parentheses if it's not the only argument:
>>> sum((x ** 2 for x in range(10)), start=1000)
1285
```

The iterable expression in the leftmost `for` clause is
evaluated immediately, so that an error raised by this expression will be
emitted at the point where the generator expression is defined,
rather than at the point where the first value is retrieved:

```python
>>> (x ** 2 for x in nonexistent_iterable)
Traceback (most recent call last):
  ...
NameError: name 'nonexistent_iterable' is not defined
```

After the expression is evaluated, an iterator is created
from the result, as if `iter` was called on it.
Any error raised when creating the iterator is also emitted immediately:

```python
>>> (x ** 2 for x in None)
Traceback (most recent call last):
  ...
TypeError: 'NoneType' object is not iterable
```

All other expressions are evaluated lazily, in the same fashion as normal
generators (that is, when the iterator is asked to yield a value):

```python
>>> iterator = (nonexistent_value for x in range(10))
>>> iterator
<generator object <genexpr> at ...>
>>> list(iterator)
Traceback (most recent call last):
  ...
NameError: name 'nonexistent_value' is not defined
```

```python
>>> iterator = (x * y for x in range(10) for y in nonexistent_iterable)
>>> iterator
<generator object <genexpr> at ...>
>>> list(iterator)
Traceback (most recent call last):
  ...
NameError: name 'nonexistent_iterable' is not defined
```

To avoid interfering with the expected operation of the generator expression
itself, `yield` and `yield from` expressions are prohibited inside
the implicitly nested scope.

If a generator expression contains either `async for`
clauses or `await` expressions it is called an
`asynchronous generator expression`.
An asynchronous generator expression returns a new
`asynchronous generator iterator`, which is an
`asynchronous iterator`.

The formal grammar for generator expressions is:

   :group: python-grammar

   generator_expression: "(" `comprehension` ")"

New in version 3.6
   Asynchronous generator expressions were introduced.

Changed in version 3.7
   Prior to Python 3.7, asynchronous generator expressions could
   only appear in `async def` coroutines.  Starting
   with 3.7, any function can use asynchronous generator expressions.

Changed in version 3.8
   `yield` and `yield from` prohibited in the implicitly nested scope.

### `yield` expressions

The `yield` keyword introduces a `yield expression`.
`yield` expressions may only occur inside function definitions;
see `yield-expression-placement` for details.

A function that contains one or more yield expressions
is a `generator function`.
At runtime, calling such a function does not run its code immediately, but instead
returns a `generator iterator` which controls execution of the underlying
function.

The `yield` keyword is usually followed by
an `expression`.
At runtime, each time the generator iterator is asked to produce the next
value, execution proceeds to the next `yield` keyword, its expression
is evaluated, and the result is used as the iterator's next value.

For example:

```python
>>> def count_to_three():
...     """A generator that produces the numbers 0 to 3"""
...     yield 0
...     yield 1
...     yield 2
...     yield 1 + 2

>>> for number in count_to_three():
...     print("got:", number)
got: 0
got: 1
got: 2
got: 3
```

See `generator-types` for details on runtime behavior and
ways to control the execution of the underlying function.

If the underlying function is defined using `async def`, it becomes an
`asynchronous generator function` instead.
For example:

```python
async def agen():
   """An asynchronous generator that produces a single value"""
   yield 123
```

Asynchronous generator functions are described separately
`below`.

#### `yield` without a value

If the expression after a `yield` keyword is omitted, the generator
iterator produces `None`:

```python
>>> def generator():
...     yield 123
...     yield

>>> for value in generator():
...     print("got:", value)
got: 123
got: None
```

#### Using `yield` as an expression

Usually, `yield` expressions are used alone on a line,
as in the examples above.
However, like other expressions, they can also be used in other contexts,
such as assignments and as parts of more complex expressions.

**See also:**

   This feature was originally added in `342` as a way to implement
   coroutines.
   While it still works, `coroutine functions`
   (using `async` and `await`) offer a better way to
   do this.

Like other expressions, `yield` expressions
can be used in assignments:

```python
>>> def generator_function():
...     value = yield 123
...     print("value of yield is:", value)
```

At runtime, when using the basic iteration protocol (`for` or
`next`), the value of a `yield` expression is `None`:

```python
>>> for value in generator_function():
...     pass
value of yield is: None
```

A different value can be given by using the generator iterator's
`generator.send` method instead of `for` or `next`:

```python
>>> generator_iterator = generator_function()
>>> next(generator_iterator)
123
>>> # The generator is now suspended at the "yield 123" expression.
>>> # Provide a value for it:
>>> generator_iterator.send("different")
value of yield is: different

Traceback (most recent call last):
StopIteration
```

A `yield` expression can also appear as part of a larger expression.
In this case, it must be enclosed in parentheses.
For example:

```python
>>> def adding_generator():
...    sum_of_yields = (yield "first number") + (yield "second number")
...    print("The sum is:", sum_of_yields)

>>> iterator = adding_generator()
>>> next(iterator)
'first number'
>>> iterator.send(1)
'second number'
>>> iterator.send(2)
The sum is: 3

Traceback (most recent call last):
StopIteration
```

Parentheses around `yield` expressions are also required in other
contexts, such as `if` statement conditions.
They can be only omitted when the `yield`
expression is:

- an `expression statement`'s only expression,
- the only expression on the right-hand side of an
  `assignment statement`, or
- the replacement field expression of a `f-string`.

#### `yield from` expressions

An expression of the form `yield from {subiterable}` is
a `yield from` expression.

Like a `yield` expression, a `yield from` expression
is only allowed in functions and turns the enclosing function into a generator.
It must be parenthesized in some contexts; `the rules`
for parentheses are the same as for `yield` expressions.

At runtime, *subiterable* -- the expression after the `yield from`
keywords -- must evaluate to an iterable.

For simple iterables, `yield from {subiterable}` is essentially
a shortened form of `for item in {subiterable}: yield item`.
Values produced by *subiterable* are passed directly
to the consumer of the current generator. For example:

```python
>>> hand_movements = ['put hands up', 'put hands down']

>>> def dance():
...     yield from hand_movements
...     yield 'turn around'
...     yield from hand_movements

>>> for move in dance():
...     print(move)
put hands up
put hands down
turn around
put hands up
put hands down
```

However, unlike an ordinary loop, `yield from` delegates the
entire generator protocol.
Any values passed in with `generator.send` and any exceptions passed
in with `generator.throw` and `generator.close` are passed
to the subiterator if it has the appropriate methods.
If this is not the case, then `generator.send` will raise
`AttributeError` or `TypeError`, while `generator.throw`
and `generator.close` will raise the passed in exception immediately.

When a `yield from` expression's *subiterable* is complete,
the `StopIteration.value`
attribute of the raised `StopIteration` instance becomes the value of
the `yield from` expression.
The value can be either set explicitly when raising
`StopIteration`, or, when the subiterator is a generator,
by returning a value from the subgenerator's underlying function:

```python
>>> def subgen():
...     yield 1
...     yield 2
...     return 3

>>> def maingen():
...     result = yield from subgen()
...     yield ('result:', result)

>>> list(maingen())
[1, 2, ('result:', 3)]
```

Changed in version 3.3
   Added `yield from <expr>` to delegate control flow to a subiterator.

**See also:**

   `380` - Syntax for Delegating to a Subgenerator
      The proposal to introduce the `yield from` syntax,
      making delegation to subgenerators easy.

#### Where `yield` expressions are allowed

A `yield` expression can only be used in the body of a
function definition.
More precisely, it can only be used when the closest enclosing *block*
is a function definition, not a module-level or class block.
(See `prog_structure` for an explanation of blocks.)
For example:

```python
class C:
    # yield is not allowed here

    def foo(self):
        yield 1  # this makes `foo` a generator function

        class NestedClass:
            # yield is not allowed here
            pass

        def nested_function():
            # this function is *not* a generator

            def double_nested():
                # this `yield` makes `double_nested` (but
                # not `nested_function`) a generator function
                yield 2
```

Due to their side effects on the containing scope, `yield` expressions
are not permitted as part of the implicitly defined scopes used to
implement `comprehensions` and
`generator expressions`.

`yield` expressions are also not permitted in
`annotation scopes`.

For `yield from` expressions, the same restrictions apply.

Changed in version 3.8
   Yield expressions prohibited in the implicitly nested scopes used to
   implement comprehensions and generator expressions.

#### Formal grammar of `yield` expressions

The formal grammar of `yield` and `yield from`
expressions is:

   :group: python-grammar

   yield_atom: "(" `yield_expression` ")"

   yield_expression:
      | 'yield' 'from' `expression`
      | 'yield' [`starred_expression_list`]

Note that `yield_expression`, the unparenthesized rule, also appears in
`python-grammar:expression_stmt`,
`python-grammar:assignment_stmt`,
`python-grammar:augmented_assignment_stmt`,
`python-grammar:annotated_assignment_stmt`, and
`python-grammar:f_expression`.

#### Examples of `yield` expressions

Here is a simple example that demonstrates the behavior of generators and
generator functions:

```python
>>> def echo(value=None):
...     print("Execution starts when 'next()' is called for the first time.")
...     try:
...         while True:
...             try:
...                 value = (yield value)
...             except Exception as e:
...                 value = e
...     finally:
...         print("Don't forget to clean up when 'close()' is called.")
...
>>> generator = echo(1)
>>> print(next(generator))
Execution starts when 'next()' is called for the first time.
1
>>> print(next(generator))
None
>>> print(generator.send(2))
2
>>> generator.throw(TypeError("spam"))
TypeError('spam')
>>> generator.close()
Don't forget to clean up when 'close()' is called.
```

Here is a more complex example that demonstrates `yield from`, including
delegation of sent values and receiving the value returned by
a subgenerator function:

```python
>>> def accumulate():
...     tally = 0
...     while True:
...         next = yield
...         if next is None:
...             return tally
...         tally += next
...
>>> def gather_tallies(tallies):
...     while True:
...         tally = yield from accumulate()
...         tallies.append(tally)
...
>>> tallies = []
>>> acc = gather_tallies(tallies)
>>> next(acc)  # Ensure the accumulator is ready to accept values
>>> for i in range(4):
...     acc.send(i)
...
>>> acc.send(None)  # Finish the first tally
>>> for i in range(5):
...     acc.send(i)
...
>>> acc.send(None)  # Finish the second tally
>>> tallies
[6, 10]
```

#### Asynchronous generator functions

The presence of a yield expression in a function or method defined using
`async def` further defines the function as an
`asynchronous generator` function.

When an asynchronous generator function is called, it returns an
asynchronous iterator known as an asynchronous generator object.
That object then controls the execution of the generator function.
An asynchronous generator object is typically used in an
`async for` statement in a coroutine function analogously to
how a generator object would be used in a `for` statement.

Calling one of the asynchronous generator's methods returns an `awaitable`
object, and the execution starts when this object is awaited on. At that time,
the execution proceeds to the first yield expression, where it is suspended
again, returning the value of the expression after `yield` to the
awaiting coroutine. As with a generator, suspension means that all local state
is retained, including the current bindings of local variables, the instruction
pointer, the internal evaluation stack, and the state of any exception handling.
When the execution is resumed by awaiting on the next object returned by the
asynchronous generator's methods, the function can proceed exactly as if the
yield expression were just another external call. The value of the yield
expression after resuming depends on the method which resumed the execution.  If
`agen.__anext__` is used then the result is `None`. Otherwise, if
`agen.asend` is used, then the result will be the value passed in to that
method.

If an asynchronous generator happens to exit early by `break`, the caller
task being cancelled, or other exceptions, the generator's async cleanup code
will run and possibly raise exceptions or access context variables in an
unexpected context--perhaps after the lifetime of tasks it depends, or
during the event loop shutdown.
To prevent this, the caller must explicitly close the async generator by calling
`agen.aclose` method to finalize the generator and ultimately detach it
from the event loop.

In an asynchronous generator function, yield expressions are allowed anywhere
in a `try` construct. However, if an asynchronous generator is not
resumed before it is finalized (by reaching a zero reference count or by
being garbage collected), then a yield expression within a `try`
construct could result in a failure to execute pending `finally`
clauses.  In this case, it is the responsibility of the event loop or
scheduler running the asynchronous generator to call the asynchronous
generator-iterator's `agen.aclose` method and run the resulting
awaitable, thus allowing any pending `finally` clauses to execute.

To handle finalization when an asynchronous generator is about to be garbage
collected, an event loop should define a *finalizer* function which takes an
asynchronous generator-iterator and schedules the awaitable returned by
`agen.aclose`. This *finalizer* may be registered by calling
`sys.set_asyncgen_hooks`. When first iterated over, an asynchronous
generator-iterator will store the registered *finalizer* to be called upon
finalization. For a reference example of a *finalizer* method see the
implementation of `asyncio.BaseEventLoop._asyncgen_finalizer_hook` in
`Lib/asyncio/base_events.py`.

The expression `yield from <expr>` is a syntax error when used in an
asynchronous generator function.

**See also:**

   `525` - Asynchronous Generators
      The proposal that expanded on `492` by adding generator capabilities to
      coroutine functions.

---
Source: Python documentation, https://docs.python.org/3/reference/expressions.html. Licence: PSF License 2, examples 0BSD.
