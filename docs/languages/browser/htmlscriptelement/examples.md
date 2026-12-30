# HTMLScriptElement: Examples

### Dynamically importing scripts

Let's create a function that imports new scripts within a document creating a `<script>` node _immediately before_ the `<script>` that hosts the following code (through `document.currentScript`).
These scripts will be **asynchronously** executed.
For more details, see the [`defer`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLScriptElement/defer) and [`async`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLScriptElement/async) properties.

```js
function loadError(oError) {
  throw new URIError(`The script ${oError.target.src} didn't load correctly.`);
}

function prefixScript(url, onloadFunction) {
  const newScript = document.createElement("script");
  newScript.onerror = loadError;
  if (onloadFunction) {
    newScript.onload = onloadFunction;
  }
  document.currentScript.parentNode.insertBefore(
    newScript,
    document.currentScript,
  );
  newScript.src = url;
}
```

This next function, instead of prepending the new scripts immediately before the `document.currentScript` element, appends them as children of the `<head>` tag.

```js
function loadError(oError) {
  throw new URIError(`The script ${oError.target.src} didn't load correctly.`);
}

function affixScriptToHead(url, onloadFunction) {
  const newScript = document.createElement("script");
  newScript.onerror = loadError;
  if (onloadFunction) {
    newScript.onload = onloadFunction;
  }
  document.head.appendChild(newScript);
  newScript.src = url;
}
```

Sample usage:

```js
affixScriptToHead("myScript1.js");
affixScriptToHead("myScript2.js", () => {
  alert('The script "myScript2.js" has been correctly loaded.');
});
```

### Checking if a script type is supported

`HTMLScriptElement.supports()` provides a unified mechanism for checking whether a browser supports particular types of scripts.

The example below shows how to check for module support, using the existence of the `noModule` attribute as a fallback.

```js
function checkModuleSupport() {
  if ("supports" in HTMLScriptElement) {
    return HTMLScriptElement.supports("module");
  }
  return "noModule" in document.createElement("script");
}
```

Classic scripts are assumed to be supported on all browsers.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLScriptElement. Licence: CC BY-SA 2.5, code examples CC0.
