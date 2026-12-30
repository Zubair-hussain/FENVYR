# FeaturePolicy

> This is experimental.
> This is not standard.

The `FeaturePolicy` interface represents the set of [Permissions Policies](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Permissions_Policy) applied to the current execution context.

## Instance methods

- `FeaturePolicy.allowsFeature` (experimental) (not standard)
  - : Returns a Boolean that indicates whether or not a particular feature is enabled in the specified context.
- `FeaturePolicy.features` (experimental) (not standard)
  - : Returns a list of names of all features supported by the User Agent. Features whose names appear on the list might not be allowed by the Permissions Policy of the current execution context and/or might be restricted by user-granted permissions.
- `FeaturePolicy.allowedFeatures` (experimental) (not standard)
  - : Returns a list of names of all features supported by the User Agent and allowed by the Permissions Policy. Note that features appearing on this list might still be behind a user permission.
- `FeaturePolicy.getAllowlistForFeature` (experimental) (not standard)
  - : Returns the allow for the specified feature.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/FeaturePolicy. Licence: CC BY-SA 2.5, code examples CC0.
