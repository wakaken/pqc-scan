<?php
$key=openssl_pkey_new(['private_key_type'=>OPENSSL_KEYTYPE_RSA,'private_key_bits'=>2048]);
openssl_sign('static non-secret message',$signature,$key,OPENSSL_ALGO_SHA256);
