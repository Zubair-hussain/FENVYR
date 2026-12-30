# Using images: Getting images to draw

The canvas API is able to use any of the following data types as an image source:

- `HTMLImageElement`
  - : These are images created using the `Image()` constructor, as well as any `<img>` element.
- `SVGImageElement`
  - : These are images embedded using the `<image>` element.
- `HTMLVideoElement`
  - : Using an HTML `<video>` element as your image source grabs the current frame from the video and uses it as an image.
- `HTMLCanvasElement`
  - : You can use another `<canvas>` element as your image source.
- `ImageBitmap`
  - : A bitmap image, eventually cropped. Used to extract part of an image, a _sprite_, from a larger image
- `OffscreenCanvas`
  - : A special kind of `<canvas>` that is not displayed and is prepared without being displayed. Using such an image source allows you to switch to it without the composition of the content being visible to the user.
- `VideoFrame`
  - : An image representing one single frame of a video.

There are several ways to get images for use on a canvas.

### Using images from the same page

We can obtain a reference to images on the same page as the canvas by using one of:

- The `document.images` collection
- The `document.getElementsByTagName()` method
- If you know the ID of the specific image you wish to use, you can use `document.getElementById()` to retrieve that specific image

If you want to use many images or [lazy-load resources](https://developer.mozilla.org/en-US/docs/Web/Performance/Guides/Lazy_loading), you probably need to wait for all the files to be available before drawing to the canvas.
The example below deals with multiple images using an async function and [`Promise.all`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Promise/all) to wait for all images to load before calling `drawImage()`:

```js
async function draw() {
  // Wait for all images to be loaded:
  await Promise.all(
    Array.from(document.images).map(
      (image) =>
        new Promise((resolve) => image.addEventListener("load", resolve)),
    ),
  );

  const ctx = document.getElementById("canvas").getContext("2d");
  // call drawImage() as usual
}
draw();
```

### Creating images from scratch

Another option is to create new `HTMLImageElement` objects in our script. To do this, we have the convenience of an `Image()` constructor:

```js
const img = new Image(); // Create new img element
img.src = "myImage.png"; // Set source path
```

When this script gets executed, the image starts loading, but if you try to call `drawImage()` before the image has finished loading, it won't do anything.
Older browsers may even throw an exception, so you need to be sure to use the [load event](https://developer.mozilla.org/en-US/docs/Web/API/HTMLElement/load_event) so you don't draw the image to the canvas before it's ready:

```js
const ctx = document.getElementById("canvas").getContext("2d");
const img = new Image();

img.addEventListener("load", () => {
  ctx.drawImage(img, 0, 0);
});

img.src = "myImage.png";
```

Whether you have `<img>` elements in your markup or you create them programmatically in JavaScript, external images may have [CORS](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS) restrictions. By default, externally fetched images [taint the canvas](https://developer.mozilla.org/en-US/docs/Web/HTML/How_to/CORS_enabled_image#security_and_tainted_canvases), preventing your site from reading data cross-origin. Using the [`crossorigin`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/img#crossorigin) attribute of an `<img>` element (reflected by the `HTMLImageElement.crossOrigin` property), you can request permission to load an image from another domain using CORS. If the hosting domain permits cross-domain access to the image, the image can be used in your canvas without tainting it.

### Embedding an image via data: URL

Another possible way to include images is via the [data: URL](https://developer.mozilla.org/en-US/docs/Web/URI/Reference/Schemes/data). Data URLs allow you to completely define an image as a Base64 encoded string of characters directly in your code.

```js
const img = new Image(); // Create new img element
img.src =
  "data:image/gif;base64,R0lGODlhCwALAIAAAAAA3pn/ZiH5BAEAAAEALAAAAAALAAsAAAIUhA+hkcuO4lmNVindo7qyrIXiGBYAOw==";
```

One advantage of data URLs is that the resulting image is available immediately without another round trip to the server. Another potential advantage is that it is also possible to encapsulate in one file all of your [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS), [JavaScript](https://developer.mozilla.org/en-US/docs/Web/JavaScript), [HTML](https://developer.mozilla.org/en-US/docs/Web/HTML), and images, making it more portable to other locations.

Some disadvantages of this method are that your image is not cached, and for larger images the encoded URL can become quite long.

### Using other canvas elements

Just as with normal images, we access other canvas elements using either the `document.getElementsByTagName()` or `document.getElementById()` method. Be sure you've drawn something to the source canvas before using it in your target canvas.

One of the more practical uses of this would be to use a second canvas element as a thumbnail view of the other larger canvas.

### Using frames from a video

You can also use frames from a video being presented by a `<video>` element (even if the video is not visible). For example, if you have a `<video>` element with the ID "myVideo", you can do this:

```js
const video = document.getElementById("myVideo");
video.currentTime = 10; // Seek to 10 seconds into the video
video.pause(); // Pause the video to freeze the frame
```

Now the `HTMLVideoElement` is at the 10 second mark, and you can draw the current frame to your canvas. To make sure that the frame is available when you call `drawImage()`, call `drawImage()` within [`requestVideoFrameCallback()`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLVideoElement/requestVideoFrameCallback#drawing_video_frames_on_a_canvas).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Canvas_API/Tutorial/Using_images. Licence: CC BY-SA 2.5, code examples CC0.
