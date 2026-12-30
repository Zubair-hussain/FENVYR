# Document: createTouchList() method

> This is not standard.

The **`Document.createTouchList()`** method creates and returns a new `TouchList` object.

## Syntax

```js
createTouchList(touch1)
createTouchList(touch1, touch2)
createTouchList(touch1, touch2, /* …, */ touchN)
```

### Parameters

- `touch1`, …, `touchN`
  - : Zero or more `Touch` objects. Firefox also
    accepts an [array](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array) of
    `Touch` objects.

### Return value

A `TouchList` object containing the `Touch` objects specified by the `touches` parameter.

## Examples

This example illustrates using the `Document.createTouchList()` method to
create `TouchList` objects.

In following code snippet, some `Touch` objects are created for the
`target` element and those touch points are then used to create some
`TouchList` objects.

```js
const target = document.getElementById("target");

// Create some touch points
const touch1 = document.createTouch(window, target, 1, 15, 20, 35, 40);
const touch2 = document.createTouch(window, target, 2, 25, 30, 45, 50);

// Create an empty TouchList objects
const list0 = document.createTouchList();

// Create a TouchList with only one Touch object
const list1 = document.createTouchList(touch1);

// Create a list with two Touch objects
const list2 = document.createTouchList(touch1, touch2);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/createTouchList. Licence: CC BY-SA 2.5, code examples CC0.
