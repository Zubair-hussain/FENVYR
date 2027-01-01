# Make pictures and videos

[Documentation](../README.md) · Tutorial

Run [setup with Create](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/INSTALL.md#install) once, and install [ffmpeg](https://ffmpeg.org) for videos and 4K. Then describe what you want, in any chat:

```
/image a red fox with a lantern in a snowy forest, 4k, wide
/edit make it sunrise
/video 20s the fox finds its way home
```

A plain sentence works too: &quot;draw a red fox in the snow&quot;. Everything is saved in the `Fenvyr` folder in your home folder.

For a video, the chat model writes the scenes, the picture model draws them, and ffmpeg adds camera moves, captions and your music. You can also use pictures you already have, which takes seconds. In a chat, type `/video 20s the way home --pictures one.png,two.png`. From a script:

```
fenvyr video "the fox finds its way home" --pictures one.png,two.png --music song.mp3 --seconds 20
```

[Source of this page: docs/TUTORIAL.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/TUTORIAL.md)
