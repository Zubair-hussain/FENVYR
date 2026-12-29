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

