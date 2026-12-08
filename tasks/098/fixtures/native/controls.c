#include <openssl/ssl.h>
#include <openssl/provider.h>
#include <stdio.h>
int main(void) {
    OSSL_PROVIDER *missing = OSSL_PROVIDER_load(NULL, "task098_nonexistent_provider");
    SSL_CTX *ctx = NULL;
    if (missing) { OSSL_PROVIDER_unload(missing); return 1; }
    puts("unavailable provider rejected");
    if (EVP_set_default_properties(NULL, "provider=unavailable_task098") != 1) return 2;
    ctx = SSL_CTX_new(TLS_client_method());
    if (ctx) { SSL_CTX_free(ctx); return 3; }
    puts("restricted backend rejected: no available TLS ciphers");
    return 0;
}
