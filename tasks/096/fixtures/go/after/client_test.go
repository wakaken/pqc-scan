package example

import (
 "crypto/ecdsa"
 "crypto/elliptic"
 "crypto/rand"
 "crypto/tls"
 "crypto/x509"
 "crypto/x509/pkix"
 "errors"
 "fmt"
 "math/big"
 "net"
 "strings"
 "testing"
 "time"
)

func certificate(t *testing.T) (tls.Certificate, []byte) {
 t.Helper()
 key, err := ecdsa.GenerateKey(elliptic.P256(), rand.Reader); if err != nil {t.Fatal(err)}
 template := &x509.Certificate{SerialNumber:big.NewInt(1),Subject:pkix.Name{CommonName:"localhost"},DNSNames:[]string{"localhost"},NotBefore:time.Now().Add(-time.Hour),NotAfter:time.Now().Add(time.Hour),KeyUsage:x509.KeyUsageDigitalSignature|x509.KeyUsageCertSign,ExtKeyUsage:[]x509.ExtKeyUsage{x509.ExtKeyUsageServerAuth},BasicConstraintsValid:true,IsCA:true}
 der, err := x509.CreateCertificate(rand.Reader,template,template,&key.PublicKey,key); if err != nil {t.Fatal(err)}
 return tls.Certificate{Certificate:[][]byte{der},PrivateKey:key}, der
}

func TestConnections(t *testing.T) {
 cert, trusted := certificate(t); _, wrong := certificate(t)
 cases := []struct{name string; groups []tls.CurveID; host string; root []byte; want string}{
  {"classical", []tls.CurveID{tls.X25519}, "localhost", trusted, "success"},
  {"default-disabled", []tls.CurveID{tls.X25519MLKEM768}, "localhost", trusted, "overlap"},
  {"explicit-disabled", []tls.CurveID{tls.X25519MLKEM768}, "localhost", trusted, "overlap"},
  {"default-hybrid", []tls.CurveID{tls.X25519MLKEM768}, "localhost", trusted, "success"},
  {"hybrid-only", []tls.CurveID{tls.X25519MLKEM768}, "localhost", trusted, "success"},
  {"nonoverlap", []tls.CurveID{tls.CurveP384}, "localhost", trusted, "overlap"},
  {"wrong-trust", []tls.CurveID{tls.X25519MLKEM768}, "localhost", wrong, "trust"},
  {"wrong-hostname", []tls.CurveID{tls.X25519MLKEM768}, "wrong.invalid", trusted, "hostname"},
 }
 for _, c := range cases { t.Run(c.name,func(t *testing.T){
  listener,err := net.Listen("tcp","127.0.0.1:0"); if err!=nil {t.Fatal(err)}; defer listener.Close()
  done:=make(chan error,1)
  go func(){
   raw,err:=listener.Accept();if err!=nil {done<-err;return};defer raw.Close()
   _=raw.SetDeadline(time.Now().Add(5*time.Second))
   server:=tls.Server(raw,&tls.Config{MinVersion:tls.VersionTLS13,MaxVersion:tls.VersionTLS13,Certificates:[]tls.Certificate{cert},CurvePreferences:c.groups})
   if err=server.Handshake();err==nil {_,err=server.Write([]byte("K"))};done<-err
  }()
  connect:=Connect
  if c.name=="default-hybrid" {t.Setenv("GODEBUG","tlsmlkem=1");connect=connectDefault}
  if c.name=="default-disabled" {t.Setenv("GODEBUG","tlsmlkem=0");connect=connectDefault}
  if c.name=="explicit-disabled" {t.Setenv("GODEBUG","tlsmlkem=0")}
  version,err:=connect(listener.Addr().String(),c.host,c.root)
  serverErr:=<-done
  switch c.want {
  case "success":if err!=nil||serverErr!=nil||version!=tls.VersionTLS13 {t.Fatalf("connection failed: %v / %v / %x",err,serverErr,version)}
  case "overlap":if err==nil||serverErr==nil||!strings.Contains(serverErr.Error(),"no key exchanges supported by both client and server") {t.Fatalf("expected no shared group: %v / %v",err,serverErr)}
  case "trust":var target x509.UnknownAuthorityError;if !errors.As(err,&target) {t.Fatalf("expected unknown authority: %v",err)}
  case "hostname":var target x509.HostnameError;if !errors.As(err,&target) {t.Fatalf("expected hostname rejection: %v",err)}
  default:t.Fatal("invalid expectation")
  }
 }) }
}

// Independent default-offer control; not the displayed explicit-group recipe.
func connectDefault(address, hostname string, rootDER []byte) (uint16, error) {
    root, err := x509.ParseCertificate(rootDER)
    if err != nil { return 0, err }
    roots := x509.NewCertPool()
    roots.AddCert(root)
    config := &tls.Config{
        CipherSuites: []uint16{tls.TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256},
        MinVersion: tls.VersionTLS13,
        RootCAs: roots,
        ServerName: hostname,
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
