package tui

import (
	"fmt"
	"image"
	_ "image/jpeg" // pictures can be edited from JPEG files
	_ "image/png"
	"os"
	"strings"
)

// picture draws a file with coloured half blocks: each character shows two
// pixels, one above the other. It returns "" when the file cannot be read.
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
