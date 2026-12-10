require 'openssl'
mode = ARGV.fetch(0)
if mode == 'old'
  raise 'wrong base wrapper' unless OpenSSL::VERSION == '3.3.0'
  raise 'unexpected groups method' if OpenSSL::SSL::SSLContext.method_defined?(:groups=)
  raise 'wrong backend' unless OpenSSL::OPENSSL_LIBRARY_VERSION.start_with?('OpenSSL 3.5.4 ')
  begin
    OpenSSL::SSL::SSLContext.new.groups = 'X25519MLKEM768'
    raise 'method unexpectedly accepted'
  rescue NoMethodError
    puts 'old wrapper rejected: groups= unavailable; backend support is insufficient'
  end
elsif mode == 'getter'
  # Controlled absent-method branch, separately labeled; not a different real build.
  OpenSSL::SSL::SSLSocket.class_eval { undef_method :group }
  load '/fixtures/ruby/after.rb'
else
  abort 'fixed negative mode required'
end
