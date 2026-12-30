# Granular Checks for Branches in Return Expressions: Support for require() of ECMAScript Modules in --module nodenext

For years, Node.js supported ECMAScript modules (ESM) alongside CommonJS modules.
Unfortunately, the interoperability between the two had some challenges.

* ESM files could `import` CommonJS files
* CommonJS files ***could not*** `require()` ESM files

In other words, consuming CommonJS files from ESM files was possible, but not the other way around.
This introduced many challenges for library authors who wanted to provide ESM support.
These library authors would either have to break compatibility with CommonJS users, "dual-publish" their libraries (providing separate entry-points for ESM and CommonJS), or just stay on CommonJS indefinitely.
While dual-publishing might sound like a good middle-ground, it is a complex and error-prone process that also roughly doubles the amount of code within a package.

Node.js 22 relaxes some of these restrictions and permits `require("esm")` calls from CommonJS modules to ECMAScript modules.
Node.js still does not permit `require()` on ESM files that contain a top-level `await`, but most other ESM files are now consumable from CommonJS files.
This presents a major opportunity for library authors to provide ESM support without having to dual-publish their libraries.

TypeScript 5.8 supports this behavior under the `--module nodenext` flag.
When `--module nodenext` is enabled, TypeScript will avoid issuing errors on these `require()` calls to ESM files.

Because this feature may be back-ported to older versions of Node.js, there is currently no stable `--module nodeXXXX` option that enables this behavior;
however, we predict future versions of TypeScript may be able to stabilize the feature under `node20`.
In the meantime, we encourage users of Node.js 22 and newer to use `--module nodenext`, while library authors and users of older Node.js versions should remain on `--module node16` (or make the minor update to [`--module node18`](#--module-node18)).

For more information, [see our support for require("esm") here](https://github.com/microsoft/TypeScript/pull/60761).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.8.html. Licence: CC BY 4.0, code MIT.
