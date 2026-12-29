// Package tui is the terminal interface.
package tui

import (
	"encoding/json"
	"fmt"
	"regexp"
	"strings"
	"time"
	"unicode"

	"github.com/charmbracelet/bubbles/spinner"
	"github.com/charmbracelet/bubbles/textarea"
	"github.com/charmbracelet/bubbles/viewport"
	tea "github.com/charmbracelet/bubbletea"
	"github.com/charmbracelet/lipgloss"
	"github.com/charmbracelet/x/ansi"

	"github.com/Zubair-hussain/fenvyr/ui/internal/engine"
)

// Engine is the part of the engine client this package needs.
type Engine interface {
	Call(method string, params map[string]any, onEvent func(engine.Event)) (json.RawMessage, error)
	Cancel()
}

