require 'openssl'
begin
  context = OpenSSL::SSL::SSLContext.new
  context.groups = 'X25519MLKEM768'
  # Backend group availability cannot be inferred from the wrapper's setter.
  raise 'restricted backend accepted group' 
rescue OpenSSL::SSL::SSLError => error
  puts "restricted backend rejected: #{error.message}"
end
