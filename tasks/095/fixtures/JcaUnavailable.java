import java.security.NoSuchAlgorithmException;
import java.security.Signature;
public class JcaUnavailable {
  public static void main(String[] args) throws Exception {
    try {
      Signature.getInstance("ML-DSA-65", "SUN");
      throw new AssertionError("unexpected native support in frozen JDK 21");
    } catch (NoSuchAlgorithmException expected) {
      System.out.println("PASS JDK21 native ML-DSA unavailable");
    }
  }
}
