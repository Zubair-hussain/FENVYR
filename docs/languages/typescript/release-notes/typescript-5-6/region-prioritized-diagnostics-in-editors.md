# Disallowed Nullish and Truthy Checks: Region-Prioritized Diagnostics in Editors

When TypeScript's language service is asked for the *diagnostics* for a file (things like errors, suggestions, and deprecations), it would typically require checking the *entire file*.
Most of the time this is fine, but in extremely large files it can incur a delay.
That can be frustrating because fixing a typo should feel like a quick operation, but can take *seconds* in a big-enough file.

To address this, TypeScript 5.6 introduces a new feature called *region-prioritized diagnostics* or *region-prioritized checking*.
Instead of just requesting diagnostics for a set of files, editors can now also provide a relevant region of a given file - and the intent is that this will typically be the region of the file that is currently visible to a user.
The TypeScript language server can then choose to provide two sets of diagnostics: one for the region, and one for the file in its entirety.
This allows editing to feel *way* more responsive in large files so you're not waiting as long for thoes red squiggles to disappear.

For some specific numbers, in our testing [on TypeScript's own `checker.ts`](https://github.com/microsoft/TypeScript/blob/7319968e90600102892a79142fb804bcbe384160/src/compiler/checker.ts), a full semantic diagnostics response took 3330ms.
In contrast, the response for the first region-based diagnostics response took 143ms!
While the remaining whole-file response took about 3200ms, this can make a huge difference for quick edits.

This feature also includes quite a bit of work to also make diagnostics report more consistently throughout your experience.
Due the way our type-checker leverages caching to avoid work, subsequent checks between the same types could often have a different (typically shorter) error message.
Technically, lazy out-of-order checking could cause diagnostics to report differently between two locations in an editor - even before this feature - but we didn't want to exacerbate the issue.
With recent work, we've ironed out many of these error inconsistencies.

Currently, this functionality is available in Visual Studio Code for TypeScript 5.6 and later.

For more detailed information, [take a look at the implementation and write-up here](https://github.com/microsoft/TypeScript/pull/57842).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.6.html. Licence: CC BY 4.0, code MIT.
