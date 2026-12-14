package example

import (
    "crypto/tls"
    "crypto/x509"
    "fmt"
    "net"
    "time"
)

// Connect uses a root certificate provisioned through an authenticated channel.
// X25519 fallback is explicitly allowed; success alone does not prove hybrid KEX.
func Connect(address, hostname string, rootDER []byte) (uint16, error) {
    root, err := x509.ParseCertificate(rootDER)
    if err != nil { return 0, err }
    roots := x509.NewCertPool()
    roots.AddCert(root)
    config := &tls.Config{
        CipherSuites: []uint16{tls.TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256},
        MinVersion: tls.VersionTLS13,
        RootCAs: roots,
        ServerName: hostname,
        CurvePreferences: []tls.CurveID{tls.X25519MLKEM768, tls.X25519},
    }
    conn, err := tls.DialWithDialer(&net.Dialer{Timeout: 5*time.Second}, "tcp", address, config)
    if err != nil { return 0, err }
    defer conn.Close()
    if err := conn.SetDeadline(time.Now().Add(5*time.Second)); err != nil { return 0, err }
    var reply [1]byte
    if _, err := conn.Read(reply[:]); err != nil { return 0, err }
    if reply[0] != 'K' { return 0, fmt.Errorf("unexpected peer response") }
    return conn.ConnectionState().Version, nil
}
