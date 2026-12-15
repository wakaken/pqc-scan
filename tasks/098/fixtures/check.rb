require 'openssl'
require 'socket'
require 'timeout'
require 'digest'
require 'open3'

def command(*args)
  out, err, status = Open3.capture3(*args)
  raise "command failed: #{args.first}: #{err}" unless status.success?
  puts out unless out.empty?
end
Dir.chdir('/tmp') do
  # Dedicated ephemeral keys stay in this container. Key bytes are never printed.
  %w[peer wrong].each do |name|
    command('openssl', 'req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-keyout', "#{name}.key", '-out', "#{name}.pem", '-days', '1', '-subj', "/CN=#{name}", '-addext', 'subjectAltName=DNS:localhost')
  end
  clients = []
  if ENV.fetch('FAMILY') == 'native'
    %w[before after].each do |stage|
      [['gcc', 'c11', 'c'], ['g++', 'c++17', 'cxx']].each do |compiler, standard, lang|
        output = "/tmp/#{stage}-#{lang}"
        command(compiler, '-x', lang == 'c' ? 'c' : 'c++', "-std=#{standard}", '-Wall', '-Wextra', '-Werror', "/fixtures/native/#{stage}.c", '-o', output, '-lssl', '-lcrypto')
        puts "binary #{stage}-#{lang} sha256=#{Digest::SHA256.file(output).hexdigest}"
        clients << ["#{stage}-#{lang}", [output], stage]
      end
    end
    command('gcc', '--version'); command('g++', '--version')
  else
    %w[before after].each { |stage| clients << ["#{stage}-ruby", ['ruby', "/fixtures/ruby/#{stage}.rb"], stage] }
    puts "Ruby #{RUBY_VERSION} wrapper #{OpenSSL::VERSION} backend #{OpenSSL::OPENSSL_LIBRARY_VERSION}"
  end
  command('openssl', 'version', '-a')
  command('openssl', 'list', '-providers')
  command('sha256sum', '/usr/lib/aarch64-linux-gnu/libssl.so.3', '/usr/lib/aarch64-linux-gnu/libcrypto.so.3')
  clients.each do |name, client, stage|
    selected = stage == 'before' ? 'X25519' : 'X25519MLKEM768'
    cases = [
      ['positive', selected, '/tmp/peer.pem', 'localhost', nil, 0, "authenticated TLS1.3 group=#{selected}"],
      ['nonoverlap', stage == 'before' ? 'X25519MLKEM768' : 'X25519', '/tmp/peer.pem', 'localhost', nil, 5, nil],
      ['untrusted', selected, '/tmp/wrong.pem', 'localhost', nil, 5, nil],
      ['hostname', selected, '/tmp/peer.pem', 'wrong.invalid', nil, 5, nil],
      ['invalidgroup', selected, '/tmp/peer.pem', 'localhost', 'INVALID_GROUP', 4, nil],
      ['unsupportedgroup', selected, '/tmp/peer.pem', 'localhost', 'X25519Kyber768Draft00', 4, nil]
    ]
    cases.each do |test, peer_group, ca, host, override, expected, message|
      listener = TCPServer.new('127.0.0.1', 0); port = listener.addr[1]; listener.close
      log = File.open("/tmp/peer-#{name}-#{test}.log", 'w')
      pid = Process.spawn('openssl', 's_server', '-accept', "127.0.0.1:#{port}", '-cert', '/tmp/peer.pem', '-key', '/tmp/peer.key', '-tls1_3', '-groups', peer_group, '-www', out: log, err: log)
      begin
        Timeout.timeout(3) do
          loop do
            begin; Socket.tcp('127.0.0.1', port, connect_timeout: 0.1) { |s| s.close }; break
            rescue Errno::ECONNREFUSED; sleep 0.02; end
          end
        end
        args = client + [ca, port.to_s, host] + (override ? [override] : [])
        out, err, status = Timeout.timeout(8) { Open3.capture3(*args) }
        expected = 1 if name.end_with?('ruby') && expected != 0
        raise "#{name}/#{test} exit=#{status.exitstatus} #{out} #{err}" unless status.exitstatus == expected
        raise 'missing negotiation result' if message && !out.downcase.include?(message.downcase)
        if name.end_with?('ruby') && override
          raise 'missing group error' unless err.include?('SSL_CTX_set1_groups_list')
        end
        if test == 'hostname'
          raise 'missing hostname rejection' unless err.include?('verify=62') || err.include?('hostname mismatch')
        elsif test == 'untrusted'
          raise 'missing trust rejection' unless err.include?('verify=18') || err.include?('self-signed certificate')
        end
        if test == 'nonoverlap'
          peer_log = File.read(log.path)
          raise 'missing no suitable key share' unless peer_log.include?('no suitable key share')
          puts 'peer rejected: no suitable key share'
        end
        puts "#{name}/#{test} exit=#{status.exitstatus} PASS #{out.strip} #{err.lines.first&.strip}"
      ensure
        Process.kill('TERM', pid) rescue nil
        Process.wait(pid) rescue nil
        log.close
      end
    end
    puts "binary stable #{name} sha256=#{Digest::SHA256.file(client.first).hexdigest}" unless name.end_with?('ruby')
  end
end
