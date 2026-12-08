#include <openssl/ssl.h>
#include <openssl/err.h>
#include <openssl/provider.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* Supply an authenticated CA file, loopback port and expected DNS hostname.
 * The fourth argument is a test-only group override; production uses the default. */
int main(int argc, char **argv) {
    int result = 1;
    OSSL_PROVIDER *provider = NULL;
    SSL_CTX *ctx = NULL;
    BIO *connection = NULL;
    SSL *ssl = NULL;
    const char *groups = argc == 5 ? argv[4] : "X25519MLKEM768";
    if ((argc != 4 && argc != 5) || argv[3][0] == '\0') return 2;
    if (OpenSSL_version_num() != 0x30500040L) {
        fprintf(stderr, "unsupported backend\n"); return 3;
    }
    provider = OSSL_PROVIDER_load(NULL, "default");
    if (!provider) { fprintf(stderr, "provider unavailable\n"); goto done; }
    ctx = SSL_CTX_new(TLS_client_method());
    if (!ctx) { fprintf(stderr, "backend unavailable\n"); goto done; }
    if (SSL_CTX_set_min_proto_version(ctx, TLS1_3_VERSION) != 1 ||
        SSL_CTX_set_max_proto_version(ctx, TLS1_3_VERSION) != 1) goto done;
    if (SSL_CTX_set1_groups_list(ctx, "X25519MLKEM768") != 1 ||
        (argc == 5 && SSL_CTX_set1_groups_list(ctx, groups) != 1)) {
        fprintf(stderr, "group rejected\n"); result = 4; goto done;
    }
    SSL_CTX_set_verify(ctx, SSL_VERIFY_PEER, NULL);
    if (SSL_CTX_load_verify_locations(ctx, argv[1], NULL) != 1) goto done;
    connection = BIO_new_ssl_connect(ctx);
    if (!connection || BIO_get_ssl(connection, &ssl) <= 0 || !ssl) goto done;
    if (SSL_set_tlsext_host_name(ssl, argv[3]) != 1 ||
        SSL_set1_host(ssl, argv[3]) != 1 ||
        BIO_set_conn_hostname(connection, "127.0.0.1") <= 0 ||
        BIO_set_conn_port(connection, argv[2]) <= 0) goto done;
    if (BIO_do_connect(connection) <= 0 || BIO_do_handshake(connection) <= 0) {
        fprintf(stderr, "handshake rejected verify=%ld\n", SSL_get_verify_result(ssl));
        result = 5; goto done;
    }
    if (SSL_get_verify_result(ssl) != X509_V_OK || SSL_version(ssl) != TLS1_3_VERSION)
        goto done;
    {
        const char *group = SSL_get0_group_name(ssl);
        if (!group || OPENSSL_strcasecmp(group, groups) != 0) goto done;
        printf("authenticated TLS1.3 group=%s\n", group);
    }
    result = 0;
done:
    if (result != 0) ERR_print_errors_fp(stderr);
    BIO_free_all(connection);
    SSL_CTX_free(ctx);
    OSSL_PROVIDER_unload(provider);
    return result;
}
