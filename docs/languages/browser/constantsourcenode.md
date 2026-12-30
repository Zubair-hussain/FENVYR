# ConstantSourceNode

The `ConstantSourceNode` interface—part of the Web Audio API—represents an audio source (based upon `AudioScheduledSourceNode`) whose output is single unchanging value. This makes it useful for cases in which you need a constant value coming in from an audio source. In addition, it can be used like a constructible `AudioParam` by automating the value of its `offset` or by connecting another node to it; see [Controlling multiple parameters with ConstantSourceNode](https://developer.mozilla.org/en-US/docs/Web/API/Web_Audio_API/Controlling_multiple_parameters_with_ConstantSourceNode).

A `ConstantSourceNode` has no inputs and exactly one monaural (one-channel) output. The output's value is always the same as the value of the `offset` parameter.

<table class="properties">
  <tbody>
    <tr>
      <th scope="row">Number of inputs</th>
      <td><code>0</code></td>
    </tr>
    <tr>
      <th scope="row">Number of outputs</th>
      <td><code>1</code></td>
    </tr>
  </tbody>
</table>

## Constructor

- `ConstantSourceNode()`
  - : Creates and returns a new `ConstantSourceNode` instance, optionally specifying an object which establishes initial values for the object's properties. As an alternative, you can use the `BaseAudioContext.createConstantSource()` factory method; see [Creating an AudioNode](https://developer.mozilla.org/en-US/docs/Web/API/AudioNode#creating_an_audionode).

## Instance properties

_Inherits properties from its parent interface, `AudioScheduledSourceNode`, and adds the following properties:_

- `offset` (read-only)
  - : An `AudioParam` which specifies the value that this source continuously outputs. The default value is 1.0.

## Instance methods

_Inherits methods from its parent interface, `AudioScheduledSourceNode`._

> [!NOTE]
> Some browsers' implementations of these methods are part of the `AudioScheduledSourceNode` interface.

- `start()`
  - : Schedules a sound to playback at an exact time.
- `stop()`
  - : Schedules a sound to stop playback at an exact time.

## Events

_Inherits events from its parent interface, `AudioScheduledSourceNode`._

> [!NOTE]
> Some browsers' implementations of these events are part of the `AudioScheduledSourceNode` interface.

- `ended`
  - : Fired whenever the `ConstantSourceNode` data has stopped playing.

## Example

In the article [Controlling multiple parameters with ConstantSourceNode](https://developer.mozilla.org/en-US/docs/Web/API/Web_Audio_API/Controlling_multiple_parameters_with_ConstantSourceNode), a `ConstantSourceNode` is created to allow one slider control to change the gain on two `GainNode`s. The three nodes are set up like this:

```js
gainNode2 = context.createGain();
gainNode3 = context.createGain();
gainNode2.gain.value = gainNode3.gain.value = 0.5;
volumeSliderControl.value = gainNode2.gain.value;

constantNode = context.createConstantSource();
constantNode.connect(gainNode2.gain);
constantNode.connect(gainNode3.gain);
constantNode.start();

gainNode2.connect(context.destination);
gainNode3.connect(context.destination);
```

This code starts by creating the gain nodes and setting them and the volume control that will adjust their value all to 0.5. Then the `ConstantSourceNode` is created by calling `AudioContext.createConstantSource()`, and the gain parameters of each of the two gain nodes are connected to the `ConstantSourceNode`. After starting the constant source by calling its `start()` method. Finally, the two gain nodes are connected to the audio destination (typically speakers or headphones).

Now, whenever the value of `constantNode.offset` changes, the gain on both `gainNode2` and `gainNode3` will change to have that same value.

To see this example in action, as well as to read the rest of the code from which these snippets were derived, see [Controlling multiple parameters with ConstantSourceNode.](https://developer.mozilla.org/en-US/docs/Web/API/Web_Audio_API/Controlling_multiple_parameters_with_ConstantSourceNode)

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/ConstantSourceNode. Licence: CC BY-SA 2.5, code examples CC0.
