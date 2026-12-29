<!-- Offline answers for common errors. Format: "## keys | language | title". Keys are matched against the error text; separate them with "; ". -->

## E0382; use of moved value; borrow of moved value | rust | A value was used after it was moved
Assigning or passing a non-Copy value (String, Vec, Box) gives it away. Pass a reference (`&x`), call `.clone()` if you truly need two copies, or restructure so the last use does the move.

