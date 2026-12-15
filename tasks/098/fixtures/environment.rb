require 'openssl'
require 'digest'
puts RUBY_DESCRIPTION
puts "openssl gem #{Gem.loaded_specs.fetch('openssl').version}"
puts "linked #{OpenSSL::OPENSSL_LIBRARY_VERSION}"
paths = $LOADED_FEATURES.select { |path| path.end_with?('/openssl.so') }
raise 'loaded OpenSSL wrapper binary missing' unless paths.length == 1
paths.concat(['/usr/lib/aarch64-linux-gnu/libssl.so.3', '/usr/lib/aarch64-linux-gnu/libcrypto.so.3', '/usr/bin/gcc', '/usr/bin/g++'])
paths.each { |path| puts "sha256 #{Digest::SHA256.file(path).hexdigest} #{path}" }
