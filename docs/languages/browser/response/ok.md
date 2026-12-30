# Response: ok property

The **`ok`** read-only property of the `Response` interface contains a Boolean stating whether the response was successful (status in the range 200-299) or not.

## Value

A boolean value.

## Examples

In our [Fetch Response example](https://github.com/mdn/dom-examples/tree/main/fetch/fetch-response) (see [Fetch Response live](https://mdn.github.io/dom-examples/fetch/fetch-response/))
we create a new `Request` object using the `Request()` constructor, passing it a JPG path.
We then fetch this request using `fetch()`, extract a blob from the response using `Response.blob`, create an object URL out of it using `URL.createObjectURL()`, and display this in an `<img>`.

> [!NOTE]
> At the top of the `fetch()` block we log the response `ok` value to the console.

```js
const myImage = document.querySelector("img");

const myRequest = new Request("flowers.jpg");

fetch(myRequest).then((response) => {
  console.log(response.ok); // returns true if the response returned successfully
  response.blob().then((myBlob) => {
    const objectURL = URL.createObjectURL(myBlob);
    myImage.src = objectURL;
  });
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Response/ok. Licence: CC BY-SA 2.5, code examples CC0.
