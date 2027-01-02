# read in ui/internal/browser/socket.go

[Documentation](../README.md) · Source reference

read returns the next whole message.

## Signature

```
func (s *socket) read() ([]byte, error)
```

## Source

```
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
```

[ui/internal/browser/socket.go, lines 73 to 114](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/socket.go#L73-L114)

## See also

- [ui/internal/browser/socket.go](../source/ui-browser-socket.md)
