package webapp

import (
	"bytes"
	"crypto/hmac"
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"io"
	"net/http"
	"strconv"
	"strings"
	"sync"
	"time"
)

// Every request carries its own code, in the header X-Fenvyr-Sign:
//
//	TIME.NONCE.BODY.CODE
//
// TIME is in milliseconds, NONCE is random, and BODY is the SHA-256 of what is
// sent. CODE is an HMAC-SHA256 over these and the address, made with a key that
// is new at every start and is never sent. So a code cannot be guessed, used
// for another request, or used twice.
const (
	signHeader = "X-Fenvyr-Sign"
	signLife   = time.Minute
	maxBody    = 40 << 20
)

type guard struct {
	key []byte
	// from refuses codes made before this start, when the key is an older one.
	from time.Time
	mu   sync.Mutex
	used map[string]time.Time
}

func newGuard(key string) *guard { return &guard{key: []byte(key), used: map[string]time.Time{}} }

func (g *guard) code(method, address, at, nonce, body string) []byte {
	m := hmac.New(sha256.New, g.key)
	_, _ = io.WriteString(m, strings.Join([]string{method, address, at, nonce, body}, "\n"))
	return m.Sum(nil)
}

// check reads the body only after the code has proved that the page sent it.
func (g *guard) check(w http.ResponseWriter, r *http.Request) error {
	p := strings.Split(r.Header.Get(signHeader), ".")
	if len(p) != 4 || len(p[1]) != 32 {
		return errors.New("open the app from the link Fenvyr printed")
	}
	at, nonce, body := p[0], p[1], p[2]
	got, err := hex.DecodeString(p[3])
	if err != nil || !hmac.Equal(got, g.code(r.Method, r.URL.RequestURI(), at, nonce, body)) {
		return errors.New("open the app from the link Fenvyr printed")
	}
	ms, err := strconv.ParseInt(at, 10, 64)
	if age := time.Since(time.UnixMilli(ms)); err != nil || age > signLife || age < -signLife || time.UnixMilli(ms).Before(g.from) {
		return errors.New("this request is too old. Try again")
	}
	if !g.first(nonce) {
		return errors.New("this request was already used")
	}
	b, err := io.ReadAll(http.MaxBytesReader(w, r.Body, maxBody))
	if err != nil {
		return errors.New("this is too large. A picture can be at most 40 MB")
	}
	if sum := sha256.Sum256(b); hex.EncodeToString(sum[:]) != body {
		return errors.New("this request was changed on its way")
	}
	r.Body = io.NopCloser(bytes.NewReader(b))
	return nil
}

// first remembers a nonce until its time could no longer be accepted anyway.
func (g *guard) first(nonce string) bool {
	g.mu.Lock()
	defer g.mu.Unlock()
	now := time.Now()
	for n, end := range g.used {
		if now.After(end) {
			delete(g.used, n)
		}
	}
	if _, again := g.used[nonce]; again {
		return false
	}
	g.used[nonce] = now.Add(2 * signLife)
	return true
}
