# engine/src/create.rs: source of Fenvyr

[Documentation](../README.md) · Source files

Pictures and videos, made on this computer.  Pictures: FLUX.2 klein through stable-diffusion.cpp. It draws, and it edits a picture you already have. Videos: several pictures with camera moves, captions and fades, joined by ffmpeg. They are not generated motion: that needs a far larger graphics card than this program is written for.

## Functions

- [`first`](../source/engine-create-first.md) 
- [`kit`](../source/engine-create-kit.md) 
- [`gallery`](../source/engine-create-gallery.md) Where everything made here is kept: ~/Fenvyr.
- [`name_for`](../source/engine-create-name-for.md) A free file name made from the first words of the request.
- [`newest_picture`](../source/engine-create-newest-picture.md) 
- [`is_picture`](../source/engine-create-is-picture.md) 
- [`size`](../source/engine-create-size.md) 
- [`shape_in`](../source/engine-create-shape-in.md) The shape at the end of a wish: &quot;a lighthouse, tall&quot; or &quot;a cat, 4k, square&quot;.
- [`dimensions`](../source/engine-create-dimensions.md) Width and height, from the first bytes of a PNG or JPEG.
- [`fit`](../source/engine-create-fit.md) The closest size of about one megapixel with the same shape.
- [`follow`](../source/engine-create-follow.md) Runs a program, passing on each line it prints. Stops when asked to.
- [`draw`](../source/engine-create-draw.md) Draws a new picture, or changes the ones in `from`.
- [`settle`](../source/engine-create-settle.md) Gives the driver time to free the memory of one model before the next one asks for it. Changing at once has crashed an…
- [`pictures_in`](../source/engine-create-pictures-in.md) `the way home --pictures a.png,b.png` is a text and a list.
- [`card_stopped`](../source/engine-create-card-stopped.md) The driver was reset, or the card ran out of memory. Another try can work.
- [`backend`](../source/engine-create-backend.md) The separate graphics card, when there is one.
- [`pick`](../source/engine-create-pick.md) 
- [`ffmpeg`](../source/engine-create-ffmpeg.md) 
- [`font`](../source/engine-create-font.md) 
- [`camera`](../source/engine-create-camera.md) The camera slowly moves in, out, left or right, a different way each time.
- [`film`](../source/engine-create-film.md) 
- [`wrap`](../source/engine-create-wrap.md) 
- [`edit_size`](../source/engine-create-edit-size.md) 
- [`wants`](../source/engine-create-wants.md) What a plain sentence asks for: a picture, a video, or neither.
- [`the_shape_can_be_said_at_the_end`](../source/engine-create-the-shape-can-be-said-at-the-end.md) 
- [`a_reset_graphics_card_is_recognised`](../source/engine-create-a-reset-graphics-card-is-recognised.md) 
- [`a_video_can_name_its_pictures`](../source/engine-create-a-video-can-name-its-pictures.md) 

[engine/src/create.rs on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
