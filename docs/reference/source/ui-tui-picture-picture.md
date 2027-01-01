# picture in ui/internal/tui/picture.go

[Documentation](../README.md) · Source reference

picture draws a file with coloured half blocks: each character shows two pixels, one above the other. It returns &quot;&quot; when the file cannot be read.

## Signature

```
func picture(path string, cols, rows int) string
```

## Source

```
func picture(path string, cols, rows int) string {
	f, err := os.Open(path)
	if err != nil {
		return ""
	}
	defer f.Close()
	img, _, err := image.Decode(f)
	if err != nil {
		return ""
	}
	b := img.Bounds()
	w, h := cols, cols*b.Dy()/max(b.Dx(), 1)
	if h > rows*2 {
		w, h = rows*2*b.Dx()/max(b.Dy(), 1), rows*2
	}
	h -= h % 2
	if w < 2 || h < 2 {
		return ""
	}
	at := func(x, y int) [3]uint32 {
		// The average of a few points in the square: enough to stop shimmer.
		var c [3]uint32
		for i := range 4 {
			for j := range 4 {
				px := b.Min.X + (x*8+i*2+1)*b.Dx()/(w*8)
				py := b.Min.Y + (y*8+j*2+1)*b.Dy()/(h*8)
				r, g, bl, _ := img.At(px, py).RGBA()
				c[0], c[1], c[2] = c[0]+r>>8, c[1]+g>>8, c[2]+bl>>8
			}
		}
		return [3]uint32{c[0] / 16, c[1] / 16, c[2] / 16}
	}
	var s strings.Builder
	for y := 0; y < h; y += 2 {
		for x := range w {
			u, d := at(x, y), at(x, y+1)
			fmt.Fprintf(&s, "\x1b[38;2;%d;%d;%dm\x1b[48;2;%d;%d;%dm▀", u[0], u[1], u[2], d[0], d[1], d[2])
		}
		s.WriteString("\x1b[0m\n")
	}
	return s.String()
}
```

## Called from

- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)
- [ui/internal/tui/tui_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go)

[ui/internal/tui/picture.go, lines 14 to 55](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/picture.go#L14-L55)

## See also

- [ui/internal/tui/picture.go](../source/ui-tui-picture.md)
