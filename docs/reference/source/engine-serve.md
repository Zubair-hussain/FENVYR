# engine/src/serve.rs: source of Fenvyr

[Documentation](../README.md) · Source files

One engine, two front doors: the command line calls `Engine::call` directly, and `serve` offers the same calls as JSON lines for the Go interface.    in:  {&quot;id&quot;:1,&quot;method&quot;:&quot;search&quot;,&quot;params&quot;:{&quot;text&quot;:&quot;login&quot;}}   out: {&quot;id&quot;:1,&quot;event&quot;:&quot;progress&quot;,&quot;data&quot;:&quot;...&quot;}   zero or more        {&quot;id&quot;:1,&quot;result&quot;:{...}}  or  {&quot;id&quot;:1,&quot;error&quot;:&quot;...&quot;}

## Functions

- [`new`](../source/engine-serve-new.md) 
- [`refresh`](../source/engine-serve-refresh.md) 
- [`load_model`](../source/engine-serve-load-model.md) 
- [`load_for`](../source/engine-serve-load-for.md) 
- [`place`](../source/engine-serve-place.md) `file.rs:12`, checked to be a real file inside the project.
- [`call`](../source/engine-serve-call.md) 
- [`plugin`](../source/engine-serve-plugin.md) 
- [`skill`](../source/engine-serve-skill.md) Instructions from a skill, the request, and the first file of the project it names.
- [`route`](../source/engine-serve-route.md) Where a plain sentence should go.
- [`chat`](../source/engine-serve-chat.md) 
- [`picture_in`](../source/engine-serve-picture-in.md) `/edit fox.png make it snow`, or `/edit make it snow` for the newest picture.
- [`image`](../source/engine-serve-image.md) 
- [`video`](../source/engine-serve-video.md) 
- [`fix`](../source/engine-serve-fix.md) 
- [`explain`](../source/engine-serve-explain.md) 
- [`ask`](../source/engine-serve-ask.md) 
- [`say`](../source/engine-serve-say.md) 
- [`split_place`](../source/engine-serve-split-place.md) Reads FILE:LINE, and FILE:LINE:COLUMN as the list of errors prints it.
- [`serve`](../source/engine-serve-serve.md) 
- [`names_a_file`](../source/engine-serve-names-a-file.md) One word with an ending, such as notes.md, is meant as a file and not as a text.

[engine/src/serve.rs on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
