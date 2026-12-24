# Runs before rqlited (modules/login-rqlite.nix), as its user: turns the two
# credentials into the files rqlited reads, in its folder on /run. Only
# cert.pem, the certificate a program on the box trusts, is for others to read.
#
# rqlited without these files would run open to anyone who reaches its
# ports, so anything missing or misshapen stops the start.

secret() {
  local value
  value=$(<"$CREDENTIALS_DIRECTORY/$1")
  if ! [[ $value =~ ^[0-9a-f]{64}$ ]]; then
    echo "rqlite: the credential $1 is not 32 bytes in hex; not starting without it" >&2
    return 1
  fi
  printf '%s' "$value"
}

password=$(secret rqlite-password)
key=$(secret rqlite-tls-key)

cd "$RUNTIME_DIRECTORY"
umask 077

# A node is a member of its own cluster under the name of its first start.
# Under another, such as after the box was renamed, it would never lead again.
name=$STATE_DIRECTORY/node-id
[[ -s $name ]] || printf '%s' "$NODE_ID" >"$name"
printf 'NODE_ID=%s\n' "$(<"$name")" >node.env

# The hex is an Ed25519 key. The bytes before it make it the PKCS#8 file
# OpenSSL reads.
printf '%s' "302e020100300506032b657004220420$key" | tr a-f A-F | basenc -d --base16 \
  | openssl pkey -inform DER -out key.pem
openssl req -x509 -new -key key.pem -config "$CERTIFICATE_CONFIG" -set_serial 1 \
  -not_before 20000101000000Z -not_after 99991231235959Z -out cert.pem

# The nodes this one talks to: itself and the boxes it was told about.
{
  cat cert.pem
  for peer in $PEER_CERTIFICATES; do
    printf '%s\n' "-----BEGIN CERTIFICATE-----" "$peer" "-----END CERTIFICATE-----" \
      | openssl x509
  done
} >trusted.pem

printf '[{"username":"losos","password":"%s","perms":["execute","query","ready","status","join"]}]\n' \
  "$password" >auth.json
chmod 0644 cert.pem
