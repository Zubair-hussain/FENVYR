# `:xr-overlay` CSS pseudo-class

> This is experimental.

The **`:xr-overlay`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [pseudo-class](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-classes), defined in the [WebXR DOM overlays](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/WebXR_DOM_overlays) module, matches the DOM overlay element when a web page is being viewed in an immersive AR or VR environment.

## Syntax

```css
:xr-overlay {
  /* ... */
}
```

## Description

The `:xr-overlay` pseudo-class matches the overlay element for the duration of an immersive session using a DOM overlay.

The overlay element is a [backdrop root](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/backdrop-filter#backdrop_root). Any `backdrop-filter` effects on the DOM overlay element or its descendants do not modify the AR camera image (if applicable) or the rendered content drawn to the immersive session's `XRWebGLLayer`.

The overlay element itself is a [stacking context](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Positioned_layout/Stacking_context) due to its fixed `position`. The stacking contexts for ancestors of the overlay element, if any, do not paint to the immersive session's display.

> [!NOTE]
> On a multi-display system, the stacking contexts for ancestors or sibling trees of the overlay element may be displayed on separate displays.

## Examples

### Basic usage

In this example, we define the overlay to be semi-transparent black, enabling content behind the overlay to be partially visible. To ensure enough contrast between content and its background, we set the `color` to `white`.

```css
:xr-overlay {
  background-color: rgb(0 0 0 / 0.5);
  color: white;
}
```

### Targeting an overlay's contents

In this example, we use the `:xr-overlay` selector to style the `<button>` elements within an XR DOM overlay.

```css
:xr-overlay button {
  background-color: white;
  color: black;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/:xr-overlay. Licence: CC BY-SA 2.5, code examples CC0.
