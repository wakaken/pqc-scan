#include <openssl/ssl.h>
#include <stdio.h>
int main(void) {
    printf("compiled headers: %s\n", OPENSSL_VERSION_TEXT);
    printf("linked runtime: %s\n", OpenSSL_version(OPENSSL_VERSION));
    return OPENSSL_VERSION_NUMBER == 0x30500040L && OpenSSL_version_num() == 0x30500040L ? 0 : 1;
}
