# HTMLScriptElement: Instance properties

_Inherits properties from its parent, `HTMLElement`._

- `HTMLScriptElement.attributionSrc`  (deprecated) (not standard)
  - : Gets and sets the [`attributionsrc`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/script#attributionsrc) attribute on a `<script>` element programmatically, reflecting the value of that attribute. `attributionsrc` specifies that you want the browser to send an `Attribution-Reporting-Eligible` header along with the script resource request. On the server-side this is used to trigger sending an `Attribution-Reporting-Register-Source` or `Attribution-Reporting-Register-Trigger` header in the response, to register a JavaScript-based [attribution source](https://developer.mozilla.org/en-US/docs/Web/API/Attribution_Reporting_API/Registering_sources#javascript-based_event_sources) or [attribution trigger](https://developer.mozilla.org/en-US/docs/Web/API/Attribution_Reporting_API/Registering_triggers#javascript-based_attribution_triggers), respectively.
- `HTMLScriptElement.async`
  - : A boolean value that controls how the script should be executed. For classic scripts, if the `async` property is set to `true`, the external script will be fetched in parallel to parsing and evaluated as soon as it is available. For [module scripts](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Modules), if the `async` property is set to `true`, the script and all their dependencies will be fetched in parallel to parsing and evaluated as soon as they are available.
- `HTMLScriptElement.blocking`
  - : A string indicating that certain operations should be blocked on the fetching of the script. It reflects the `blocking` attribute of the `<script>` element.
- `HTMLScriptElement.charset` (deprecated)
  - : A string representing the character encoding of an external script. It reflects the [`charset`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/script#charset) attribute.
- `HTMLScriptElement.crossOrigin`
  - : A string reflecting the [CORS setting](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/crossorigin) for the script element. For classic scripts from other [origins](https://developer.mozilla.org/en-US/docs/Glossary/Origin), this controls if error information will be exposed.
- `HTMLScriptElement.defer`
  - : A boolean value that controls how the script should be executed. For classic scripts, if the `defer` property is set to `true`, the external script will be executed after the document has been parsed, but before firing `DOMContentLoaded` event. For [module scripts](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Modules), the `defer` property has no effect.
- `HTMLScriptElement.event` (deprecated)
  - : A string; an obsolete way of registering event handlers on elements in an HTML document.
- `HTMLScriptElement.fetchPriority`
  - : An optional string representing a hint given to the browser on how it should prioritize fetching of an external script relative to other external scripts. If this value is provided, it must be one of the possible permitted values: `high` to fetch at a high priority, `low` to fetch at a low priority, or `auto` to indicate no preference (which is the default). It reflects the `fetchpriority` attribute of the `<script>` element.
- `HTMLScriptElement.innerText`
  - : A property that represents the inline text content of the `<script>` element as though it were rendered text.
    The property accepts either a `TrustedScript` object or a string.
- `HTMLScriptElement.integrity`
  - : A string that contains inline metadata that a browser can use to verify that a fetched resource has been delivered without unexpected manipulation. It reflects the `integrity` attribute of the `<script>` element.
- `HTMLScriptElement.noModule`
  - : A boolean value that if true, stops the script's execution in browsers that support [ES modules](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Modules) — used to run fallback scripts in older browsers that do _not_ support JavaScript modules.
- `HTMLScriptElement.referrerPolicy`
  - : A string that reflects the [`referrerPolicy`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/script#referrerpolicy) HTML attribute indicating which referrer to use when fetching the script, and fetches done by that script.
- `HTMLScriptElement.src`
  - : A `TrustedScriptURL` or string representing the URL of an external script; this can be used as an alternative to embedding a script directly within a document.
    It reflects the `src` attribute of the `<script>` element.
- `HTMLScriptElement.text`
  - : A property that represents the inline text content of the `<script>` element.
    The property accepts either a `TrustedScript` object or a string.
    It acts the same way as the [`textContent`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLScriptElement/textContent) property.
- `HTMLScriptElement.textContent`
  - : A property that represents the inline text content of the `<script>` element.
    The property is redefined from `Node` to support `TrustedScript` as an input.
    On this element it behaves exactly like the [`text`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLScriptElement/text) property.
- `HTMLScriptElement.type`
  - : A string representing the type of the script.
    It reflects the `type` attribute of the `<script>` element.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLScriptElement. Licence: CC BY-SA 2.5, code examples CC0.
