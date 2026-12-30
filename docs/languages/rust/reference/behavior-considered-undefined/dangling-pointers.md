# Behavior considered undefined: Dangling pointers

[dangling]: #dangling-pointers

A reference/pointer is "dangling" if not all of the bytes it [points to] are part of the same live [allocation] (so in particular they all have to be part of *some* allocation).

> [!NOTE]
> This implies that the dynamic size of a Rust value (as determined by `size_of_val`) must never exceed `isize::MAX`, since it is impossible for a single allocation to be larger than `isize::MAX`.

> [!NOTE]
> This also implies that if the [size is 0][zero-sized], then the pointer is trivially never "dangling" (even if it is a null pointer).

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/behavior-considered-undefined.html. Licence: MIT or Apache-2.0.
