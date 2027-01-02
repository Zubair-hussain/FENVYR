package browser

import (
	"bufio"
	"crypto/rand"
	"encoding/base64"
	"encoding/binary"
	"errors"
	"fmt"
	"io"
	"net"
	"net/http"
	"net/url"
	"time"
)

// socket is the small part of the WebSocket protocol that the browser speaks
// with us: whole text messages, on this computer only.
type socket struct {
	conn net.Conn
	r    *bufio.Reader
}

const maxMessage = 64 << 20

func dial(address string) (*socket, error) {
	u, err := url.Parse(address)
	if err != nil {
		return nil, err
	}
	conn, err := net.DialTimeout("tcp", u.Host, 5*time.Second)
	if err != nil {
		return nil, err
	}
	k := make([]byte, 16)
	if _, err = rand.Read(k); err == nil {
		_ = conn.SetDeadline(time.Now().Add(5 * time.Second))
		_, err = fmt.Fprintf(conn, "GET %s HTTP/1.1\r\nHost: %s\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: %s\r\nSec-WebSocket-Version: 13\r\n\r\n",
			u.RequestURI(), u.Host, base64.StdEncoding.EncodeToString(k))
	}
	r := bufio.NewReader(conn)
	var res *http.Response
	if err == nil {
		res, err = http.ReadResponse(r, nil)
	}
	if err == nil && res.StatusCode != http.StatusSwitchingProtocols {
		err = errors.New("the browser refused the connection")
	}
	if err != nil {
		_ = conn.Close()
		return nil, err
	}
	return &socket{conn, r}, nil
}

func (s *socket) write(op byte, data []byte) error {
	h := []byte{0x80 | op}
	switch n := len(data); {
	case n < 126:
		h = append(h, 0x80|byte(n))
	case n < 1<<16:
		h = binary.BigEndian.AppendUint16(append(h, 0x80|126), uint16(n))
	default:
		h = binary.BigEndian.AppendUint64(append(h, 0x80|127), uint64(n))
	}
	// A client must mask what it sends. The mask hides nothing, so it can be zero.
	h = append(h, 0, 0, 0, 0)
	_, err := s.conn.Write(append(h, data...))
	return err
}

// read returns the next whole message.
func (s *socket) read() ([]byte, error) {
	var out []byte
	for {
		h := make([]byte, 2)
		if _, err := io.ReadFull(s.r, h); err != nil {
			return nil, err
		}
		n := uint64(h[1] & 0x7f)
		if n >= 126 {
			size := 2
			if n == 127 {
				size = 8
			}
			b := make([]byte, 8)
			if _, err := io.ReadFull(s.r, b[8-size:]); err != nil {
				return nil, err
			}
			n = binary.BigEndian.Uint64(b)
		}
		if n > maxMessage || uint64(len(out))+n > maxMessage {
			return nil, errors.New("the page is too large")
		}
		data := make([]byte, n)
		if _, err := io.ReadFull(s.r, data); err != nil {
			return nil, err
		}
		switch h[0] & 0x0f {
		case 8:
			return nil, io.EOF
		case 9:
			if err := s.write(10, data); err != nil {
				return nil, err
			}
		case 10:
		default:
			out = append(out, data...)
			if h[0]&0x80 != 0 {
				return out, nil
			}
		}
	}
}
