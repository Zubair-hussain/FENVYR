# Document: images property

The **`images`** read-only property of the `Document` interface returns a [collection](https://developer.mozilla.org/en-US/docs/Web/API/HTMLCollection) of the [images](https://developer.mozilla.org/en-US/docs/Web/API/HTMLImageElement) in the current HTML document.

## Value

An `HTMLCollection` providing a live list of all of the images contained in the current document.
Each entry in the collection is an `HTMLImageElement` representing a single image element.

## Usage notes

You can use either JavaScript array notation or the `item()` method on the returned collection to access the items in the collection.
The following are equivalent:

```js
firstImage = imageCollection.item(0);

firstImage = imageCollection[0];
```

## Examples

This example looks through the list of images and finds those named `"banner.gif"`.

```js
for (const image of document.images) {
  if (image.src === "banner.gif") {
    console.log("Found the banner");
  }
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/images. Licence: CC BY-SA 2.5, code examples CC0.
