import java.security.*;
import java.security.spec.X509EncodedKeySpec;
import java.nio.charset.StandardCharsets;
public class BeforeJca {
  public static final class Packet {
    private final byte[] publicSpki;
    private final byte[] signature;
    public Packet(byte[] publicSpki, byte[] signature) {
      this.publicSpki = publicSpki.clone(); this.signature = signature.clone();
    }
    public byte[] publicSpki() { return publicSpki.clone(); }
    public byte[] signature() { return signature.clone(); }
  }
  public static Packet sign(byte[] data) throws Exception {
    KeyPairGenerator generator = KeyPairGenerator.getInstance("RSA", "SunRsaSign");
    generator.initialize(2048);
    KeyPair pair = generator.generateKeyPair();
    Signature signer = java.security.Signature.getInstance("SHA256withRSA", "SunRsaSign");
    signer.initSign(pair.getPrivate());
    signer.update(data);
    return new Packet(pair.getPublic().getEncoded(), signer.sign());
  }
  public static boolean verify(byte[] data, Packet received) throws Exception {
    // Transfer public SPKI and signature to the verifier over an authenticated channel.
    PublicKey publicKey = KeyFactory.getInstance("RSA", "SunRsaSign")
        .generatePublic(new X509EncodedKeySpec(received.publicSpki()));
    Signature verifier = java.security.Signature.getInstance("SHA256withRSA", "SunRsaSign");
    verifier.initVerify(publicKey);
    verifier.update(data);
    return verifier.verify(received.signature());
  }
  public static void main(String[] args) throws Exception {
    byte[] data = "migration test".getBytes(StandardCharsets.UTF_8);
    Packet received = sign(data); // Fresh keys; never reuse an RSA private key for ML-DSA.
    if (!verify(data, received)) throw new IllegalStateException("verification failed");
    System.out.println("BeforeJca: signature verified with public-only verifier");
  }
}
