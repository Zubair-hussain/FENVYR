# GPUSupportedFeatures

The **`GPUSupportedFeatures`** interface of the `WebGPU API` is a [`Set`-like object](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Set#set-like_browser_apis) that describes additional functionality supported by a `GPUAdapter`.

The `GPUSupportedFeatures` object for the current adapter is accessed via the `GPUAdapter.features` property — use this to test what features your current setup supports. To create a `GPUDevice` with a specific feature enabled, you need to specify it in the `requiredFeatures` array of the `GPUAdapter.requestDevice()` descriptor.

Not all features will be available to WebGPU in all browsers that support it, even if the underlying hardware supports those features. This could be due to constraints in the underlying system, browser, or adapter. For example:

- The underlying system might not be able to guarantee exposure of a feature in a way that is compatible with a certain browser.
- The browser vendor might not have found a secure way to implement support for that feature, or might just not have gotten round to it yet.

If you want to use a specific additional feature in a WebGPU app, test it thoroughly.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/GPUSupportedFeatures. Licence: CC BY-SA 2.5, code examples CC0.
