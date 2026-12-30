# HTMLGeolocationElement: Examples

### Basic usage

For minimal examples that use the `<geolocation>` element and its associated `HTMLGeolocationElement` object to return location data, see our [basic example](https://mdn.github.io/dom-examples/geolocation-element/basic-example/) ([source code](https://github.com/mdn/dom-examples/tree/main/geolocation-element/basic-example)) and [basic watch example](https://mdn.github.io/dom-examples/geolocation-element/basic-watch-example/) ([source code](https://github.com/mdn/dom-examples/tree/main/geolocation-element/basic-watch-example)).

See the [`<geolocation>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/geolocation#basic_usage_example) reference page for a walkthrough.

### Embedded map example

This example uses the `<geolocation>` element to retrieve your current location, which is plotted on a map rendered using [Leaflet JS](https://leafletjs.com/). The example also uses a regular `<button>` fallback to retrieve the location data in non-supporting browsers.

#### HTML

We include a `<geolocation>` element with an `autolocate` attribute so that the browser will attempt to retrieve location data automatically, provided `geolocation` permission was previously granted. Inside the `<geolocation>` element we nest a `<button>` fallback, which will be rendered in browsers that do not support `<geolocation>` to enable location data to be requested.

```html
<geolocation autolocate>
  <button id="fallback">Use location</button>
</geolocation>
```

Next, we include a `<p>` element to print status messages and errors into.

```html
<p id="status">Status:</p>
```

Finally, we include a `<div>` element to render the map into.

```html
<div id="map"></div>
```

#### JavaScript

In our script, we start off by grabbing a reference to the status `<p>` element:

```js
const statusElem = document.querySelector("#status");
```

Next, we detect whether the `<geolocation>` element is supported by testing `typeof HTMLGeolocationElement === "function"`:

```js
if (typeof HTMLGeolocationElement === "function") {
  // <geolocation> is supported
} else {
  // <geolocation> is not supported; use fallback button
}
```

If `<geolocation>` is supported, the `if` block executes. It starts by grabbing a reference to the `<geolocation>` element:

```js
const geo = document.querySelector("geolocation");
```

Next, we add a `location` event listener to the resulting `HTMLGeolocationElement` object, to detect when the location data request is returned. If the data is returned successfully, we access it via the `HTMLGeolocationElement.position` property, and retrieve the latitude and longitude values. We log those to the console, then plot them on a map by passing them into the `drawMap()` function (which we will define later) along with a reference to the `HTMLGeolocationElement` object. If the data request fails, we access the error via the `HTMLGeolocationElement.error` property and log the error message to the console.

```js
geo.addEventListener("location", () => {
  if (geo.position) {
    console.log(
      `${geo.position.coords.latitude},${geo.position.coords.longitude}`,
    );
    drawMap(geo.position.coords.latitude, geo.position.coords.longitude, geo);
  } else if (geo.error) {
    console.log(geo.error.message);
  }
});
```

Next up, we add `promptdismiss` and `promptaction` event listeners to the resulting `HTMLGeolocationElement` object. These allow us to run functions in response to the user dismissing the `<geolocation>` prompt, or choosing an option from the prompt, respectively.

```js
geo.addEventListener("promptdismiss", notifyUserRetrySelection);
geo.addEventListener("promptaction", notifyUserGrantPermission);
```

Finally for the `if` block, we define the `notifyUserRetrySelection()` and `notifyUserGrantPermission()` functions referenced in the previous two event listeners. The former prints a message to the status paragraph telling the user to press the button again and allow location, as in this case, we will always want them to retry. The latter uses the `HTMLGeolocationElement.permissionStatus` property to check whether the permission status is `denied` or `prompt` and if so, we ask them to press the button again and allow location. We don't need to ask this if they already granted permission.

```js
function notifyUserRetrySelection() {
  statusElem.textContent =
    'Please press the "Use location" button again and allow location for this site.';
}

function notifyUserGrantPermission() {
  if (geo.permissionStatus === "denied" || geo.permissionStatus === "prompt") {
    statusElem.textContent =
      'Please press the "Use location" button again and allow location for this site.';
  }
}
```

If `<geolocation>` is not supported, the `else` block executes. This starts by grabbing a reference to the fallback `<button>` element:

```js
const fallback = document.querySelector("#fallback");
```

Next, we add a `click` event handler to the resulting `HTMLButtonElement` object. Inside, we use a `Geolocation.getCurrentPosition()` call to emulate the success and failure cases in the `HTMLGeolocationElement` code path. The result is the same — we either plot the location data on a map by passing it into the `drawMap()` function (along with a reference to the `HTMLButtonElement` object), or print the error message to the status paragraph.

```js
fallback.addEventListener("click", () => {
  navigator.geolocation.getCurrentPosition(
    (position) => {
      drawMap(position.coords.latitude, position.coords.longitude, fallback);
    },
    (error) => {
      statusElem.textContent += `${error.message}, `;
    },
  );
});
```

The final step is to define the `drawMap()` function, which takes the latitude and longitude data as arguments, along with a reference to the button that triggered the command. The function body uses [Leaflet JS](https://leafletjs.com/) code (see the [Leaflet Quick Start Guide](https://leafletjs.com/examples/quick-start/) for an explanation) to plot the user's location on a map, prints a success message to the status paragraph, and hides the button. The last step is a simplification to stop the code erroring if the user presses the button again after success.

```js
function drawMap(lat, long, btn) {
  const map = L.map("map").setView([lat, long], 13);
  L.tileLayer("https://tile.openstreetmap.org/{z}/{x}/{y}.png", {
    maxZoom: 19,
    attribution:
      '&copy; <a href="http://www.openstreetmap.org/copyright">OpenStreetMap</a>',
  }).addTo(map);
  const marker = L.marker([lat, long]).addTo(map);

  statusElem.textContent = "Map drawn successfully.";
  btn.style.display = "none";
}
```

#### Result

See this code [running live](https://mdn.github.io/dom-examples/geolocation-element/embedded-map/) ([source code](https://github.com/mdn/dom-examples/tree/main/geolocation-element/embedded-map)). Try viewing the demos in a supported browser and an unsupported browser if possible, and note the difference in permissions dialog flow when you allow permission to use `geolocation`.

Also try the following:

- After you've allowed `geolocation` permission and seen the map render, try revoking that permission using the available browser controls and then refresh the page to rest the example.
- Now try denying permission to use `geolocation` or dismissing the permission dialog and note how the `promptdismiss` and `promptaction` event listeners we set up earlier cause a message to be printed to the status paragraph to help the user use the page.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLGeolocationElement. Licence: CC BY-SA 2.5, code examples CC0.
