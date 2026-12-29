<!-- Offline answers for common errors. Format: "## keys | language | title". Keys are matched against the error text; separate them with "; ". -->

## E0382; use of moved value; borrow of moved value | rust | A value was used after it was moved
Assigning or passing a non-Copy value (String, Vec, Box) gives it away. Pass a reference (`&x`), call `.clone()` if you truly need two copies, or restructure so the last use does the move.

## E0499; more than once at a time | rust | Two mutable borrows at once
Only one `&mut` may be alive. End the first borrow before starting the second, split the data with `split_at_mut`, or borrow different fields directly.

## E0502; also borrowed as immutable; also borrowed as mutable | rust | Read and write borrows overlap
Copy out what you need first (`let n = v.len();`), then do the change. The borrow ends at its last use, so reordering lines is often enough.

## E0505; cannot move out of | rust | A borrowed value was moved
A reference to it is still in use. Finish with the reference first, or clone the value.

## E0507; behind a shared reference | rust | Cannot take a value out through a reference
Use `.clone()`, `.as_ref()`, `Option::take`, or `std::mem::take` on a mutable reference.

## E0308; mismatched types | rust | The type is not what was expected
Read "expected X, found Y". Convert numbers with `as` or `try_into()`, `&str` to `String` with `.to_string()`. If it found `()`, remove the `;` after the last expression.

## E0425; cannot find value; cannot find function | rust | This name does not exist here
Check spelling, add a `use` line, or prefix it with its module or `self.`.

## E0433; unresolved import; E0432 | rust | A path or crate cannot be found
Add the crate to Cargo.toml, declare the file with `mod name;`, or fix the `use` path.

## E0277; is not satisfied | rust | A type lacks a required trait
Derive or implement the trait. For `?`, the function's error type must convert from the inner one. Index with `usize`.

## E0106; missing lifetime specifier | rust | A returned reference needs a lifetime
Say which input it comes from: `fn f<'a>(x: &'a str) -> &'a str`. Or return an owned value.

## E0373; may outlive the current function | rust | A closure borrows something that may be gone
Add `move` before the closure. Clone first if you still need the value.

## E0384; cannot assign twice to immutable; E0596; as mutable | rust | The variable is not mutable
Declare it with `let mut`, or take `&mut self` or `&mut T`.

## E0599; no method named | rust | This type has no such method
Bring the trait into scope with `use`, check spelling, or unwrap the Option or Result first.

## E0004; non-exhaustive patterns | rust | A match misses some cases
Add the listed cases, or `_ =>` as the last arm.

## E0597; does not live long enough | rust | A reference outlives its value
Declare the value in an outer scope, or return the owned value.

## index out of bounds | rust | Index past the end
Use `.get(i)`, which returns an Option, and check loop bounds: `0..v.len()`, not `0..=v.len()`.

## called `Option::unwrap()`; called `Result::unwrap()` | rust | unwrap on None or Err
Handle the empty case with `match`, `if let`, `?` or `unwrap_or`.

## attempt to subtract with overflow; attempt to add with overflow | rust | A number went out of range
Unsigned numbers cannot go below zero. Use `checked_sub`, `saturating_sub`, or a signed type.

## declared and not used | go | A variable is never used
First check whether a later line was meant to use this variable: that is a common cause, and the right fix is to use it there. Delete it only if nothing needs it. To ignore a result, assign it to `_`.

## imported and not used | go | An import is never used
Delete the import line. `goimports` does this for you.

## undefined: | go | This name does not exist
Check spelling and capital letters, import the package, or build the whole folder (`go run .`) and not one file.

## cannot use | go | The type does not match
Convert explicitly, such as `int64(x)` or `strconv.Itoa(n)`. For interfaces, check that every method exists and whether it needs a pointer receiver.

## missing return | go | A path ends without returning
Add a return after the last if or loop.

## nil pointer dereference | go | A nil pointer was used
Check err before using the result, and make sure the struct was created. Look at the first line of your own code in the trace.

## assignment to entry in nil map | go | The map was never created
Create it first: `m := make(map[string]int)`.

## index out of range | go | Index past the end of a slice
Check `len(s)` first. Loops should use `i < len(s)`.

## all goroutines are asleep; deadlock | go | Every goroutine is waiting
A channel has no reader or writer. Close channels when done, receive in another goroutine, and match every `wg.Add` with `Done`.

## concurrent map | go | A map is used by several goroutines
Protect it with a `sync.Mutex` or use `sync.Map`. Run `go test -race`.

## no required module provides package | go | A dependency is missing
Run `go mod tidy`.

## Cannot read properties of undefined; Cannot read properties of null; is undefined | javascript | A value was undefined
The thing before the dot is missing. Use `a?.b`, give a default, or wait for the data to load. In React, start state as `[]` and not empty if you call `.map`.

## is not a function | javascript | Something that is not a function was called
Check the import (default or named), the spelling, and whether a variable has the same name.

## is not defined | javascript | A name does not exist
Declare or import it. `window` and `document` do not exist in Node.

## Unexpected token; Unexpected end of input; missing ) | javascript | Syntax error
Look just before the marked spot for a missing bracket, comma or quote. "Unexpected end" means a `{` or `(` was never closed. `Unexpected token '<'` in JSON means the server sent HTML.

## Assignment to constant variable | javascript | A const was changed
Use `let` if the value must change.

## await is only valid | javascript | await outside an async function
Mark the function `async`, or use a module (`.mjs` or `"type": "module"`).

## Cannot use import statement; require is not defined | javascript | Two module systems are mixed
Set `"type": "module"` in package.json for import, or use `.cjs` for require.

## Cannot find module; ERR_MODULE_NOT_FOUND | javascript | A module cannot be found
Run `npm install`, check the relative path, and include the file extension in ES modules.

## Too many re-renders | react | State is set while rendering
Pass a function, `onClick={() => set(1)}`, not `onClick={set(1)}`. Move updates into an effect or handler.

## Rendered more hooks; Invalid hook call; Rendered fewer hooks | react | Hooks ran in the wrong place
Call hooks at the top of a component, never inside an if, a loop or after an early return.

## unique "key" | react | List items need a key
Give each item a stable id: `<li key={item.id}>`. Avoid the index if the list can change order.

## Maximum update depth exceeded | react | An effect triggers itself
The effect changes something in its own dependency list. Remove that dependency, or use the function form `set(x => x + 1)`.

## Hydration failed; did not match | react | Server and browser HTML differ
Do not use dates, random values or `window` during the first render. Set them in `useEffect`.

## TS2322; TS2345; is not assignable to | typescript | The type does not fit
Compare both types in the message. Fix the value, widen the declared type, or narrow with a check. Avoid `as any`.

## TS2339; does not exist on type | typescript | This property is not on the type
Fix the spelling, add it to the interface, or narrow the union first.

## TS2532; TS18048; possibly 'undefined'; TS18047; possibly 'null' | typescript | The value may be missing
Check it with `if (x)`, use `x?.y`, or give a default with `??`.

## TS7006; implicitly has an 'any' type | typescript | A parameter has no type
Write its type.

## TS2304; Cannot find name | typescript | A name does not exist
Import it, or install its types: `npm i -D @types/node`.

## segmentation fault; SIGSEGV; access violation | c | Memory was used that is not yours
Usual causes: a NULL or freed pointer, an index past the end, or a pointer to a finished function's local. Build with `-g -fsanitize=address` to get the exact line.

## double free; use-after-free; free(): invalid pointer | c | Memory was freed wrongly
Free each block once, then set the pointer to NULL. Only free what malloc returned.

## buffer overflow; stack smashing | c | A write went past the end of an array
Leave room for the final `\0`, and use sized calls such as snprintf.

## undefined reference to; unresolved external symbol | cpp | The linker cannot find a function
Compile and link the file that defines it, add the library with `-l`, and place libraries after your sources. In C++, wrap C headers in `extern "C"`. Templates belong in headers.

## implicit declaration of function | c | A function is used before it is declared
Include its header, or write a prototype above.

## expected ';' | c | A semicolon is missing
It is usually missing at the end of the line above. Structs and classes need `;` after `}`.

## was not declared in this scope; use of undeclared identifier | cpp | A name does not exist here
Include the header, add `std::`, or fix the spelling.

## incompatible pointer; invalid conversion | cpp | The pointer type is wrong
Check `*` and `&`. C++ needs a cast from `void*`: `static_cast<int*>(malloc(n))`.

## no matching function for call | cpp | No version of the function accepts these arguments
Compare the argument types and `const` with the listed candidates.

## IndentationError; unexpected indent; expected an indented block | python | Indentation is wrong
Use four spaces everywhere, never tabs. Every line that ends in `:` needs an indented line after it.

## NameError | python | A name does not exist
Define or import it before this line, and check spelling.

## AttributeError; 'NoneType' object | python | The object has no such attribute
If it says NoneType, an earlier call returned None. Methods such as `list.sort()` return None.

## KeyError | python | The key is not in the dictionary
Use `d.get(key)` or check `key in d`.

## IndexError | python | Index past the end
Check `len(x)`, and remember that the last index is `len(x) - 1`.

## ModuleNotFoundError; ImportError | python | A package cannot be imported
Install it in the same environment with `python -m pip install name`. Do not give your own file the same name as a package.

## TypeError | python | Wrong type or number of arguments
Compare the call with the definition. Convert text with `int()` or `str()`.

## UnboundLocalError; referenced before assignment | python | A local variable was read too early
Assigning inside a function makes the name local. Pass it in, or use `nonlocal` or `global`.

## RecursionError; maximum recursion depth | python | A function calls itself for ever
Add or fix the case that stops it.

## was never closed; invalid syntax; unterminated string literal | python | Syntax error
Look for a missing bracket, quote or colon, often on the line above.

## NullPointerException | java | A null was used
Check for null or use Optional. Modern Java names the null variable in the message.

## cannot find symbol | java | A name does not exist
Check spelling and imports, and that the variable is in scope.

## ConcurrentModificationException | java | A list was changed while looping over it
Use `removeIf` or an Iterator.

## incompatible types | java | The type does not fit
Cast it, parse it, or change the declared type.

## detected dubious ownership; merge conflict; CONFLICT | git | Git needs a decision
For a conflict, open the file, keep the right lines between `<<<<<<<` and `>>>>>>>`, delete the markers, then `git add`.
