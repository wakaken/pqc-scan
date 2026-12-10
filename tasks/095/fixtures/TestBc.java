import java.security.*;
import java.nio.charset.StandardCharsets;
public class TestBc {
  static void check(boolean ok, String label) {
    if (!ok) throw new AssertionError(label);
    System.out.println("PASS " + label);
  }
  public static void main(String[] args) throws Exception {
    BeforeBc.main(args);
    AfterBc.main(args);
    byte[] data = "migration test".getBytes(StandardCharsets.UTF_8);
    AfterBc.Packet packet = AfterBc.sign(data);
    check(!AfterBc.verify("altered".getBytes(StandardCharsets.UTF_8), packet), "message tamper");
    byte[] changed = packet.signature().clone(); changed[0] ^= 1;
    check(!AfterBc.verify(data, new AfterBc.Packet(packet.publicSpki(), changed)), "signature tamper");
    AfterBc.Packet other = AfterBc.sign(data);
    check(!AfterBc.verify(data, new AfterBc.Packet(other.publicSpki(), packet.signature())), "wrong public key");
    try {
      Signature.getInstance("ML-DSA-65", "Missing095");
      throw new AssertionError("missing provider accepted");
    } catch (NoSuchProviderException expected) { check(true, "missing provider rejected"); }
    try {
      Signature.getInstance("ML-DSA-65", "SunRsaSign");
      throw new AssertionError("wrong provider accepted");
    } catch (NoSuchAlgorithmException expected) { check(true, "wrong provider rejected"); }
    KeyPairGenerator rsa = KeyPairGenerator.getInstance("RSA"); rsa.initialize(2048);
    try {
      Signature.getInstance("ML-DSA-65", "BC").initSign(rsa.generateKeyPair().getPrivate());
      throw new AssertionError("RSA private key accepted");
    } catch (InvalidKeyException expected) { check(true, "RSA private key reuse rejected"); }
  }
}
