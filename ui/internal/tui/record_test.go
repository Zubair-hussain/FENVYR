package tui

import (
	"encoding/json"
	"os"
	"strconv"
	"strings"
	"sync"
	"testing"
	"time"

	tea "github.com/charmbracelet/bubbletea"
	"github.com/charmbracelet/lipgloss"
	"github.com/muesli/termenv"

	"github.com/Zubair-hussain/fenvyr/ui/internal/engine"
)

// TestRecord is a tool, not a check: it uses the real interface and engine,
// and saves every screen for pictures and videos. See videos/terminal.py.
//
//	FENVYR_RECORD=out.json FENVYR_ROOT=folder FENVYR_SIZE=100x30 FENVYR_TYPE="/fix\n/image a fox"
func TestRecord(t *testing.T) {
	out := os.Getenv("FENVYR_RECORD")
	if out == "" {
		t.Skip("only for making pictures and videos")
	}
	lipgloss.SetColorProfile(termenv.TrueColor)
	lipgloss.SetHasDarkBackground(true)
	c, err := engine.Start(os.Getenv("FENVYR_ROOT"))
	if err != nil {
		t.Fatal(err)
	}
	defer c.Close()
	cols, rows, _ := strings.Cut(os.Getenv("FENVYR_SIZE"), "x")
	w, _ := strconv.Atoi(cols)
	h, _ := strconv.Atoi(rows)
	type frame struct {
		At     float64 `json:"at"`
		Screen string  `json:"screen"`
	}
	var (
		mu     sync.Mutex
		frames []frame
		do     func(tea.Cmd)
		start  = time.Now()
		m      = New(c, os.Getenv("FENVYR_SHOW"))
	)
	update := func(msg tea.Msg) {
		mu.Lock()
		_, cmd := m.Update(msg)
		// Drawing takes minutes, so long waits keep one screen every two seconds.
		now := time.Since(start).Seconds()
		long := m.busy != "" && time.Since(m.started) > 6*time.Second && len(frames) > 0 && now-frames[len(frames)-1].At < 2
		if v := m.View(); !long && (len(frames) == 0 || frames[len(frames)-1].Screen != v) {
			frames = append(frames, frame{now, v})
		}
		mu.Unlock()
		do(cmd)
	}
	do = func(cmd tea.Cmd) {
		if cmd == nil {
			return
		}
		go func() {
			switch msg := cmd().(type) {
			case nil:
			case tea.BatchMsg:
				for _, c := range msg {
					do(c)
				}
			default:
				update(msg)
			}
		}()
	}
	m.send = update
	idle := func() {
		for {
			time.Sleep(150 * time.Millisecond)
			mu.Lock()
			busy := m.busy != ""
			mu.Unlock()
			if !busy {
				return
			}
		}
	}
	update(tea.WindowSizeMsg{Width: w, Height: h})
	do(m.Init())
	idle()
	for text := range strings.SplitSeq(os.Getenv("FENVYR_TYPE"), "\n") {
		for _, r := range text {
			update(tea.KeyMsg{Type: tea.KeyRunes, Runes: []rune{r}})
			time.Sleep(35 * time.Millisecond)
		}
		time.Sleep(300 * time.Millisecond)
		if !strings.HasSuffix(text, "/") {
			update(tea.KeyMsg{Type: tea.KeyEnter})
			idle()
		}
		time.Sleep(400 * time.Millisecond)
	}
	b, _ := json.Marshal(frames)
	if err := os.WriteFile(out, b, 0o600); err != nil {
		t.Fatal(err)
	}
}
