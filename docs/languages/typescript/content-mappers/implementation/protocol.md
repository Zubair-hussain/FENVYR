# Implementing content mappers: Protocol

A content mapper communicates with TypeScript using JSON-RPC over STDIO.
A JSON schema of the content mapper protocol types can be found in the TypeScript npm package, under `/schemas/contentmapper.schema.json`.
TypeScript will spawn content mappers and send requests as needed.
A content mapper must not send requests or notifications to TypeScript; only responses.
The basic requests that a content mapper must handle are [`initialize`](#initialize), [`openProject`](#openproject), [`transform`](#transform), and [`closeProject`](#closeproject).

### `initialize`

TypeScript will spawn the content mapper process using the command specified in the `"exec"` option of the content mapper's `package.json`.
It will then send an `initialize` request containing a list of position encodings that TypeScript supports, and optionally a locale that the mapper should use for its diagnostics.

```ts
/** Parameters for the initialize request. */
export interface InitializeParams {
    /** BCP 47 locale for mapper-authored diagnostic messages, when configured. */
    locale?: string;
    /** Coordinate spaces accepted by the host. */
    positionEncodings: PositionEncoding[];
}

/** Coordinate space for mappings and diagnostics: UTF-8 byte offsets or UTF-16 code unit offsets. */
export type PositionEncoding = "utf-8" | "utf-16";
```

The content mapper must respond with one of the supported position encodings that it will use throughout, and also a diagnostic source string that will be used to identify diagnostics emitted by the content mapper.
This diagnostic source string is used as the LSP's `Diagnostic.source`, and it will be displayed to users in the editor.
For instance, if your content mapper specifies the `vue` diagnostic source, a content mapper diagnostic with message `Unused '@vue-expect-error' directive` and code `2578` will show up in the editor as `Unused '@vue-expect-error' directive. vue(2578)`.
The diagnostic source must not be `typescript`, `tsc`, or any other extension supported by TypeScript (`ts`, `tsx`, `json`, `js`, etc), so that the content mapper diagnostics are not confused with regular TypeScript diagnostics.

Note that if your content mapper is implemented in JavaScript/TypeScript, you should use position encoding `utf-16`, as JavaScript strings are represented using UTF-16.

```ts
/** Response to the initialize request. */
export interface InitializeResult {
    positionEncoding: PositionEncoding;
    /**
     * Prefix for mapper-authored diagnostic codes. It must not be whitespace-only or, ignoring case, typescript, tsc,
     * or a native source extension without its leading dot.
     */
    diagnosticSource: string;
}
```

After initialization, the content mapper must be ready to receive the other kinds of requests.

Note that the protocol will only change in backward-compatible ways after its official release.
New features may be added via LSP-like capabilities negotiation in `initialize`.

### `openProject`

The first time TypeScript needs to transform a file in a project, it will send an `openProject` request containing a project handle that uniquely identifies the project, the project's compiler options, the content mapper options specified in the project's `tsconfig.json`, and optionally a path to a tsconfig for that project, if one exists.

Note that the compiler options are the _resolved_ compiler options, not the raw options specified by the user. For example. the `module` and `jsx` option values are numeric enums instead of strings.

```ts
/** Parameters for the openProject request. */
export interface OpenProjectParams {
    /** Absolute project configuration file name, or an empty string when there is none. */
    configFileName: string;
    /** Opaque, process-local project handle assigned by the host. */
    projectHandle: string;
    /** Mapper entry's options from the project's contentMappers configuration. */
    options?: Record<string, unknown>;
    /** Project's effective compiler options, serialized by the host. */
    compilerOptions: CompilerOptions;
}
```

The content mapper must respond to this request.
On `openProject`, the content mapper should validate the project's content mapper options.
If there are validation errors, the content mapper response should contain the diagnostics for those errors.
These diagnostics contain a message and a code, and their location is specified as a path of property names and array indices relative to the `options` object sent in the request.

Additionally, if the content mapper specified `dynamicConfig: true` in its manifest, the response must contain a `configIdentity`: a stable fingerprint of all *dynamically discovered configuration* that can affect transforms for the project.
This config identity is opaque to TypeScript, and it, along with the project's compiler options and other relevant configs, is used as a key to cache the results of [transforming](#transform) content-mapped files.

A dynamically configured content mapper should also include `watchedFiles` in its response. TypeScript watches these files in `--watch` mode and in the language server and reloads the content mapper project when they change by sending a [`closeProject`](#closeproject) followed by another `openProject`.
If changes to the watched files affect the content mapper's transform behavior, that mapper must return a different `configIdentity` for this new `openProject` request.

```ts
/**
 * Response to an openProject request. Only mappers declaring dynamicConfig may return a non-empty configIdentity or
 * watchedFiles.
 */
export interface OpenProjectResult {
    /**
     * Stable fingerprint of all dynamic configuration affecting transforms. It must be non-empty for dynamicConfig
     * mappers; otherwise it must be empty or omitted.
     */
    configIdentity?: string;
    /** Absolute file names whose changes may alter configIdentity or transform output. */
    watchedFiles?: string[];
    /** Diagnostics reporting invalid mapper options. */
    optionDiagnostics?: OptionDiagnosticResult[];
}

export interface OptionDiagnosticResult {
    /** Property names and array indices relative to the mapper entry's options object. */
    path: (string | number)[];
    messageText: string;
    code: number;
}
```

As an example, if a project uses the Vue content mapper, its content mapper options can specify a Vue target version.
One way to configure the Vue target is to specify `target: "auto"`:

`project/tsconfig.json`:
```jsonc
{
  "compilerOptions": {
    // ...
  },
  "contentMappers": [
    {
      "package": "@vue/content-mapper",
      "extensions": [".vue"],
      "options": {
        "target": "auto" // Vue content mapper's target
      }
    }
  ]
}
```

Under this target option, the Vue content mapper reads the nearest `node_modules/vue/package.json` to determine the Vue version:

`project/node_modules/vue/package.json`:
```jsonc
{
  "name": "vue",
  "version": "3.5.46", // version that the content mapper will use
  "description": "The progressive JavaScript framework for building modern web UI.",
  // ...
}
```

If the nearest `node_modules/vue/package.json`'s version changes from `3.5.46` to `3.6.0`, it affects the virtual content produced by the content mapper for a Vue file.
Therefore the Vue content mapper's manifest needs to specify `dynamicConfig: true`, its `openProject` response needs to encode the Vue version `3.5.46` in the `configIdentity`, and the response can specify `project/node_modules/vue/package.json` as a watched file.

Note that compiler options will only be sent by TypeScript as part of the `openProject` request.
The content mapper should store the compiler options for each opened project and associate them with the project's handle so that it can use them during a [`transform`](#transform) request.

Also note that a single content mapper process must be able to handle multiple projects, because TypeScript tries to reuse a content mapper process for any project that matches that content mapper.

### `transform`

When a content-mapped file is [included in a TypeScript program](/docs/handbook/content-mappers/introduction.html#including-content-mapped-files), TypeScript will need to transform that file into a file it can understand.
For instance, if there's a TS file in a program that imports a content-mapped file:

`index.ts`:
```ts
import { createApp } from 'vue'
import UserList from './UserList.vue'

createApp(UserList).mount('#app')
```

Then TypeScript needs to transform `UserList.vue` into e.g. a TS or JS file.
To do that, it sends a `transform` request to the content mapper.
That request will have the absolute filename of the *original file* (e.g. `/home/blah/project/file1.vue`), the content of that file, and the handle of the project that file belongs to.

```ts
/** Parameters for the transform request. */
export interface TransformParams {
    /** Absolute name of the content-mapped source file. */
    fileName: string;
    /** Original source text. */
    content: string;
    /** Handle for the project configuration opened for this transform. */
    projectHandle: string;
}
```

The content mapper should then respond with information about the content-mapped *virtual file*: its transformed content, its extension (e.g. `.ts`, `.tsx`, etc.), *span mappings* between spans in the virtual file and the original file, and diagnostic directives for the virtual file (e.g. `@ts-expect-error`).

```ts
/** Canonical output for one input file, with optional mapper diagnostics and supplemental compiler inputs. */
export interface TransformResult extends MappedOutput {
    /** Mapper-authored errors in original-source coordinates. */
    diagnostics?: Diagnostic[];
    /** Additional unnamed compiler inputs associated with this source file. */
    supplemental?: SupplementalOutput[];
}

/** Virtual source text and its mapping to the original input. */
export interface MappedOutput {
    /** Virtual source text. */
    text: string;
    /** Extension determining the virtual source file's syntax. */
    extension: ".js" | ".jsx" | ".mjs" | ".cjs" | ".ts" | ".tsx" | ".mts" | ".cts" | ".json";
    /**
     * Span map tuples in the selected position encoding. Absent, null, or empty mappings describe fully synthesized
     * output.
     */
    mappings?: SpanMapSegment[] | null;
    diagnosticDirectives?: DiagnosticDirectives;
}
```

#### Span mappings

A *span* is a pair of a position and a length within a given file's source text.
The position and length use the `positionEncoding` specified in a session's `initialize` request.
*Span mappings* correlate spans in the original file and virtual file:

![Span mappings between original Lisp code `(+ 1 2 "oops")` and TypeScript virtual code `add(1, 2, "oops")`. + maps to add, 1 and 2 and "oops" match verbatim between the original and virtual.](/images/docs/content-mappers/add-span-mappings.svg)

TypeScript needs these mappings to emit diagnostics and to power other language server features.
In the CLI, these mappings are used to show TypeScript-generated diagnostics in the original, non-TypeScript content; in the example above, the following diagnostic is shown:

```
add.lisp:7:13 - error TS2345: Argument of type 'string' is not assignable to parameter of type 'number'.

1 (+ 1 2 "oops")
         ~~~~~~
```

For more details, see [More on span mappings](#more-on-span-mappings-and-language-features).

#### Diagnostic directives

A content mapper can have its own diagnostic directives, whose scoping rules can be different from TypeScript's `// @ts-ignore` or `// @ts-expect-error`.
For instance, Vue supports the `@vue-expect-error` directive:

`File.vue`:
```vue

<div
  :id="firstError"
  :title="secondError"
></div>
```

`File.ts`:
```ts
__VLS_asFunctionalElement1(
    __VLS_intrinsics.div,
    __VLS_intrinsics.div,
)({
    id: (__VLS_ctx.firstError),
    title: (__VLS_ctx.secondError),
});
```

The expect-error directive in Vue applies to errors on every line of the `<div>` element in the original text, which are broken up into multiple lines in the virtual text too. This behavior can’t be replicated with any number of `// @ts-expect-error` directives.
Instead, the content mapper can return `diagnosticDirectives` in the transform result, which specify an original span corresponding to ``, a virtual span, and a policy of either `DiagnosticDirectivePolicy.Expect` or `DiagnosticDirectivePolicy.Ignore`, indicating the TypeScript semantics of the directive, similar to `// @ts-expect-error` or `// @ts-ignore`, respectively.
TypeScript will suppress bind/check diagnostics in that virtual span according to the policy, and report unused `Expect` directives as diagnostics in the original content. Unused-directive diagnostics are stored once in `unusedExpectDirectiveDiagnostics` and referenced by index from directive tuples.

```ts

/** Shared unused-expect diagnostics and compact diagnostic directive tuples. */
export interface DiagnosticDirectives {
    unusedExpectDirectiveDiagnostics: UnusedExpectDirectiveDiagnostic[];
    /** Directives with non-overlapping virtual ranges. */
    directives: MappedDiagnosticDirective[];
}

/** Diagnostic directive policy: 0 ignores diagnostics; 1 expects a diagnostic. */
export type DiagnosticDirectivePolicy = 0 | 1;

/** Diagnostic reported when an expect directive suppresses no diagnostic. */
export interface UnusedExpectDirectiveDiagnostic {
    code: number;
    messageText: string;
}

/**
 * [originalStart, originalLength, virtualStart, virtualEnd, policy, unusedExpectDirectiveIndex?]. Expect directives
 * require a valid original range. An omitted index selects the only shared unused-expect diagnostic and requires
 * exactly one such diagnostic.
 */
export type MappedDiagnosticDirective = [
    /** Original start offset. It is ignored for ignore directives if the original range is invalid. */
    originalStart: number,
    /** Original span length. It is ignored for ignore directives if the original range is invalid. */
    originalLength: number,
    /** Inclusive virtual start offset. */
    virtualStart: number,
    /** Exclusive virtual end offset, which must not precede the start. */
    virtualEnd: number,
    /** Diagnostic directive policy: 0 ignores diagnostics; 1 expects a diagnostic. */
    policy: DiagnosticDirectivePolicy,
    /** Index into unusedExpectDirectiveDiagnostics, used by expect directives. */
    unusedExpectDirectiveIndex?: number,
];
```

#### Diagnostics

In its transform result, a content mapper can return diagnostics for unparseable content in a content mapped file.
Note that these errors are treated by TypeScript as parse errors, and so they block binding and type checking for the virtual file; you shouldn't use those diagnostics to return semantic errors (see [this issue](https://github.com/microsoft/TypeScript/issues/65462)).
Errors in the virtual content itself are handled by TypeScript like those in any other file, with the exceptions already mentioned in [span mappings](#span-mappings).

```ts
/** Mapper-authored error in original-source coordinates using the selected position encoding. */
export interface Diagnostic {
    messageText: string;
    start: number;
    length: number;
    code: number;
}
```

#### Failure handling

If the content mapper fails in an unexpected way (e.g., crashes or doesn’t conform to the protocol), TypeScript reports a localized diagnostic and treats the file as an empty TypeScript file.
After five failures in a single project, TypeScript stops attempting to transform files with that content mapper and issues a final diagnostic reporting the failure.

#### Supplemental output

A content mapper may return supplemental virtual files in its transform result when an original file contributes more than one virtual file, such as an Astro component containing multiple script blocks:

`Buttons.astro`:
```tsx
<button id="hello">Hello</button>
<button id="goodbye">Goodbye</button>

<script>
const button = document.querySelector('#hello');
button?.addEventListener('click', () => alert('Hello'));
</script>

<script>
const button = document.querySelector('#goodbye');
button?.addEventListener('click', () => alert('Goodbye'));
</script>
```
Canonical virtual file `Buttons.tsx`:
```tsx
export default function Buttons() {
  return (
    <>
      <button id="hello">Hello</button>
      <button id="goodbye">Goodbye</button>
    </>
  );
}
```
Supplemental virtual files:
First script block:
```ts
const button = document.querySelector('#hello');
button?.addEventListener('click', () => alert('Hello'));

export {};
```
Second script block:
```ts
const button = document.querySelector('#goodbye');
button?.addEventListener('click', () => alert('Goodbye'));

export {};
```

TypeScript automatically includes these supplemental files in the same program as the canonical virtual file.
Supplemental virtual files receive compiler-assigned virtual file names based on their order and extension, but those names cannot be imported directly.
Imports written inside supplemental virtual files resolve relative to the directory containing the original file.

```ts
export type SupplementalOutput = MappedOutput;
```

### `closeProject`

TypeScript will send a `closeProject` request containing the project handle of the project that should be closed.
This request means the content mapper can let go of information stored about that particular project.
The content mapper must respond with a null response.

TypeScript will typically close a project if it doesn't need it anymore, if a project's relevant compiler options change, or, as mentioned in [`openProject`](#openproject), if the content mapper has dynamic configurations and a watched file changes.

```ts
/** Parameters for the closeProject request. */
export interface CloseProjectParams {
    projectHandle: string;
}
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/content-mappers/Implementation.html. Licence: CC BY 4.0, code MIT.
