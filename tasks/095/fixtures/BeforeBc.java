import java.security.*;
import java.security.spec.X509EncodedKeySpec;
import java.nio.charset.StandardCharsets;
import org.bouncycastle.jce.provider.BouncyCastleProvider;
public class BeforeBc {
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
    Security.addProvider(new BouncyCastleProvider());
    KeyPairGenerator generator = KeyPairGenerator.getInstance("RSA", "BC");
    generator.initialize(2048);
    KeyPair pair = generator.generateKeyPair();
    Signature signer = java.security.Signature.getInstance("SHA256withRSA", "BC");
    signer.initSign(pair.getPrivate());
    signer.update(data);
    return new Packet(pair.getPublic().getEncoded(), signer.sign());
  }
  public static boolean verify(byte[] data, Packet received) throws Exception {
    Security.addProvider(new BouncyCastleProvider());
    // Transfer public SPKI and signature to the verifier over an authenticated channel.
    PublicKey publicKey = KeyFactory.getInstance("RSA", "BC")
        .generatePublic(new X509EncodedKeySpec(received.publicSpki()));
    Signature verifier = java.security.Signature.getInstance("SHA256withRSA", "BC");
    verifier.initVerify(publicKey);
    verifier.update(data);
    return verifier.verify(received.signature());
  }
  public static void main(String[] args) throws Exception {
    byte[] data = "migration test".getBytes(StandardCharsets.UTF_8);
    Packet received = sign(data); // Fresh keys; never reuse an RSA private key for ML-DSA.
    if (!verify(data, received)) throw new IllegalStateException("verification failed");
    System.out.println("BeforeBc: signature verified with public-only verifier");
  }
}
