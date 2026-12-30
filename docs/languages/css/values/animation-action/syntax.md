# <animation-action>: Syntax

The `<animation-action>` enumerated type is specified using one of the following values:

- `none`
  - : No action is specified for the animation.
- `play`
  - : The animation will play, resume (if paused), or restart (if currently finished) in the same direction as its current direction of play.
- `play-forwards`
  - : As `play`, except that the animation's `playbackRate` is adjusted if required (flipping it to positive if negative) so that the animation will play forwards.
- `play-backwards`
  - : As `play`, except that the animation's `playbackRate` is adjusted if required (flipping it to negative if positive) so that the animation will play in reverse.
- `play-once`
  - : As `play`, except that once the animation has played through all its iterations, it won't be triggered again. Like `play`, if an animation is paused, `play-once` will resume playing it; unlike `play`, it won't replay a finished animation.
- `pause`
  - : The animation will pause.
- `replay`
  - : As `play`, except that the animation is put back to the start.
- `reset`
  - : As `pause`, except that the animation is put back to the start.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/animation-action. Licence: CC BY-SA 2.5, code examples CC0.
