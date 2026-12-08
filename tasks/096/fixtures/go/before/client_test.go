package example

import (
 "crypto/ecdsa"
 "crypto/elliptic"
 "crypto/rand"
 "crypto/tls"
 "crypto/x509"
 "crypto/x509/pkix"
 "errors"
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
  {"hybrid-only", []tls.CurveID{tls.X25519MLKEM768}, "localhost", trusted, "overlap"},
  {"nonoverlap", []tls.CurveID{tls.CurveP384}, "localhost", trusted, "overlap"},
  {"wrong-trust", []tls.CurveID{tls.X25519}, "localhost", wrong, "trust"},
  {"wrong-hostname", []tls.CurveID{tls.X25519}, "wrong.invalid", trusted, "hostname"},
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
  version,err:=Connect(listener.Addr().String(),c.host,c.root)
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
