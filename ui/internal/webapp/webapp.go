// Package webapp serves the app window: a page on this computer only.
package webapp

import (
	"context"
	"crypto/rand"
	"crypto/subtle"
	"embed"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net"
	"net/http"
	"os"
	"path/filepath"
	"strings"
	"sync"
	"time"
	"unicode/utf8"

	"github.com/Zubair-hussain/fenvyr/ui/internal/engine"
)

//go:embed index.html app.css app.js
var files embed.FS

// Engine is the part of the engine client this package needs.
type Engine interface {
	Call(method string, params map[string]any, onEvent func(engine.Event)) (json.RawMessage, error)
	Cancel()
}

