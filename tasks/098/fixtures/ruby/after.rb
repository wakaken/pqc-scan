require 'openssl'
require 'socket'
require 'timeout'

# Provision ca_file through an authenticated channel; hostname is the peer DNS name.
ca_file, port, hostname, override = ARGV
abort 'expected CA file, port and hostname' unless ca_file && port && hostname && !hostname.empty?
abort 'unsupported wrapper' unless OpenSSL::VERSION == '4.0.0'
abort 'unsupported backend' unless OpenSSL::OPENSSL_LIBRARY_VERSION.start_with?('OpenSSL 3.5.4 ')
context = OpenSSL::SSL::SSLContext.new
abort 'unavailable groups method' unless context.respond_to?(:groups=)
abort 'unavailable group observation' unless OpenSSL::SSL::SSLSocket.method_defined?(:group)
context.min_version = OpenSSL::SSL::TLS1_3_VERSION
context.max_version = OpenSSL::SSL::TLS1_3_VERSION
context.verify_mode = OpenSSL::SSL::VERIFY_PEER
context.verify_hostname = true
context.ca_file = ca_file
context.groups = 'X25519MLKEM768'
context.groups = override if override
Timeout.timeout(5) do
  Socket.tcp('127.0.0.1', Integer(port), connect_timeout: 3) do |tcp|
    ssl = OpenSSL::SSL::SSLSocket.new(tcp, context)
    ssl.hostname = hostname
    begin
      ssl.connect
      raise 'unverified peer' unless ssl.verify_result == OpenSSL::X509::V_OK
      raise 'wrong protocol' unless ssl.ssl_version == 'TLSv1.3'
      raise 'wrong negotiated group' unless ssl.group&.casecmp?(override || 'X25519MLKEM768')
      puts "authenticated TLS1.3 group=#{ssl.group}"
    ensure
      ssl.close
    end
  end
end
