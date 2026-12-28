# Release signing key, made on your own machine

The terminal client `losos` is downloaded from this repository's GitHub
releases. Its SHA-256 sits on the same page, so whoever can change a release
can change both. The release key prevents that: `losos self-update`, the LosOS
app and `install.mjs` contain its public half and refuse a release that is not
signed with it.

The public half is in `admin-ui/tui/release-key.pem`. The steps below made it,
and make the next one if this one is ever lost or leaked.

The private key follows the same rule as the Secure Boot key
(`../secure-boot/`): it is made on the operator's own computer, never on a
box or in CI, and leaves it exactly once, into the secret CI signs with.

## Make the key, once

Needs OpenSSL 3 and `gh`.

1. Make the key and its public half:

   ```sh
   umask 077
   mkdir ~/losos-release-key && cd ~/losos-release-key
   openssl genpkey -algorithm ed25519 -out losos-release.key
   openssl pkey -in losos-release.key -pubout -out losos-release.pem
   ```

2. Copy `losos-release.key` to two places that are not this computer, such
   as a password manager and a USB stick in a drawer. Do this before the
   next step.

3. Give CI the private half, as a secret of the `secure-boot` environment,
   which only `main` and `v*` tags can read:

   ```sh
   gh secret set LOSOS_RELEASE_KEY --env secure-boot --repo dasmatus/losos < losos-release.key
   ```

4. Put `losos-release.pem` below the comment in
   `admin-ui/tui/release-key.pem`, in place of any older key, and open a pull request. The secret has to
   be there first: once the public half is merged, `cli-release.yml` fails a
   release it cannot sign instead of publishing it unsigned.

Every tag from then on is signed. A `losos` built before it does not know the
key and still checks the SHA-256 alone, so it updates to the first signed
release as before and checks signatures from then on.

The newest release from before the key has no signature, so an installer or
app built after the merge refuses it. Sign it by running the workflow for its
tag, or make a new tag:

```sh
gh workflow run cli-release.yml --repo dasmatus/losos --ref main -f tag=v0.8.0
```

## What is signed

The signature is over `losos-linux-x86_64-<tag>.sha256` and is published
beside it as `losos-linux-x86_64-<tag>.sha256.sig`, 64 raw bytes. That file
names the program with its tag, so an old signed release cannot be presented as
a newer one. To check one by hand:

```sh
openssl pkeyutl -verify -pubin -inkey losos-release.pem -rawin \
  -in losos-linux-x86_64-<tag>.sha256 -sigfile losos-linux-x86_64-<tag>.sha256.sig
sha256sum -c losos-linux-x86_64-<tag>.sha256
```

## If the key is lost or leaked

A client trusts one key, the one it was built with. A new key means every
installed `losos` refuses the next release, and its owner installs that
release by hand from the releases page, once. After a leak, also delete the
`LOSOS_RELEASE_KEY` secret at once and look through the releases for files
that CI did not attach.
