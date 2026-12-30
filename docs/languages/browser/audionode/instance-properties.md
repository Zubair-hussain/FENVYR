# AudioNode: Instance properties

- `AudioNode.context` (read-only)
  - : Returns the associated `BaseAudioContext`, that is the object representing the processing graph the node is participating in.
- `AudioNode.numberOfInputs` (read-only)
  - : Returns the number of inputs feeding the node. Source nodes are defined as nodes having a `numberOfInputs` property with a value of `0`.
- `AudioNode.numberOfOutputs` (read-only)
  - : Returns the number of outputs coming out of the node. Destination nodes — like `AudioDestinationNode` — have a value of `0` for this attribute.
- `AudioNode.channelCount`
  - : Represents an integer used to determine how many channels are used when [up-mixing and down-mixing](https://developer.mozilla.org/en-US/docs/Web/API/Web_Audio_API/Basic_concepts_behind_Web_Audio_API#up-mixing_and_down-mixing) connections to any inputs to the node. Its usage and precise definition depend on the value of `AudioNode.channelCountMode`.
- `AudioNode.channelCountMode`
  - : Represents an enumerated value describing the way channels must be matched between the node's inputs and outputs.
- `AudioNode.channelInterpretation`
  - : Represents an enumerated value describing the meaning of the channels. This interpretation will define how audio [up-mixing and down-mixing](https://developer.mozilla.org/en-US/docs/Web/API/Web_Audio_API/Basic_concepts_behind_Web_Audio_API#up-mixing_and_down-mixing) will happen.
    The possible values are `"speakers"` or `"discrete"`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/AudioNode. Licence: CC BY-SA 2.5, code examples CC0.
