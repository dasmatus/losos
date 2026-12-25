# Secure Boot signing key, made on your own machine

Release ISOs are signed so a UEFI firmware can verify the stick before
anything on it runs: the medium's loader is one unified kernel image
(kernel, initrd, command line) signed with the LosOS *db* key, and that
loader checks the system image's hash before mounting it
(`modules/secure-boot.nix`). The handbook's *Secure Boot and signed media*
page is for owners; this page is for the operator.

The private key follows the same rule as the official-edge root key
(`../edge-identity/`): it is made **on the operator's own computer**, never
on a box or in CI, and it leaves that computer exactly once,
into the secret CI signs with. There is no sign-in gate here,
because GitHub already does that check: only someone who can set the environment
secret and merge the certificate into `main` can put a key into use.

## Make the key, once

Needs `openssl` and Bun, nothing else.

```sh
bun docs/provisioning/secure-boot/keygen.ts ~/losos-secure-boot
```

That makes, and refuses to ever overwrite:

| file                       | what                                                   | where it goes                                    |
| -------------------------- | ------------------------------------------------------ | ------------------------------------------------ |
| `losos-secure-boot-db.key` | the private key, RSA 2048, mode 0600                   | offline storage; the `SECURE_BOOT_DB_KEY` secret |
| `losos-secure-boot-db.pem` | the self-signed certificate, 10 years                  | `nix/keys/secure-boot-db.pem`, every release         |
| `losos-secure-boot-db.cer` | the same certificate in DER                            | firmware enrolment dialogs; every release        |

Then:

1. **The secret.** `gh secret set SECURE_BOOT_DB_KEY --env secure-boot
   --repo dasmatus/losos < ~/losos-secure-boot/losos-secure-boot-db.key`.
   It is a secret of the `secure-boot` environment, never a repository
   secret: GitHub hands repository secrets to pull requests from this
   repository's own branches, and the environment admits only `main` and
   tags `v*` (Settings > Environments > secure-boot > Deployment branches
   and tags). The `iso` and `release-media` jobs name that environment on
   those refs alone. CI writes the key to a temporary file for the length
   of one `losos-sign-iso` call and deletes it. Pull requests never receive it,
   and their ISOs are unsigned.
2. **The certificate.** Append the `.pem` below the comment in
   `nix/keys/secure-boot-db.pem` and open a pull request. From the merge on:
   - the `iso` job on `main` signs the ISO's loader and boots it under OVMF
     with the certificate enrolled (`nix/tests/iso-boot.py --firmware uefi-sb
     --enroll nix/keys/secure-boot-db.pem`), beside the test with stock keys,
     which must refuse it;
   - every release signs the ISO and `SHA256SUMS`, and attaches
     `SHA256SUMS.sig`, the `.pem` and the `.cer`;
   - the medium carries the certificate at `EFI/losos/` for firmware
     "enroll from file" dialogs;
   - if the secret is missing or signing fails, the release still
     publishes, with the unsigned ISO, a warning on the run and *Not
     signed* in the release notes. Check the notes after tagging, and
     push a new tag once signing works again.
3. **Keep the key offline.** Losing it means a new key and a new enrolment
   on every machine that trusts the old one. Leaking it means anyone can
   sign a medium those machines trust, and the only remedy is the same new
   key plus asking every owner to remove the old certificate from `db`.

## Microsoft's certificates stay

Owners add the LosOS certificate to `db`; they do not replace Microsoft's.
Windows' boot manager, other distributions' shim and the option ROMs on
graphics and network cards are signed under Microsoft's certificates, and a
`db` without them stops all three. The handbook page says so and names the
firmware buttons and the `sbctl enroll-keys --microsoft` flag that keep them.
CI's test with the enrolled certificate
(`nix/tests/iso-boot.py --firmware uefi-sb`) starts from OVMF's Microsoft
variable store and adds the LosOS certificate to it, and
`nix/tests/secure-boot.nix` boots both the LosOS medium and Ubuntu's
Microsoft-signed shim on that combined store.

What this does not do is make Microsoft sign the LosOS loader. A stick that
boots on a stock PC with nothing enrolled needs a shim signed with
Microsoft's third-party UEFI CA, which means passing the public review at
`github.com/rhboot/shim-review` and submitting the shim through Microsoft's
Partner Center with an EV code-signing certificate. Only the project's owner
can do that, and shim would then load the UKI against a LosOS certificate
built into it. Nothing in the repository depends on it.

## Rotation

Run `keygen.ts` with a new directory, replace the secret, replace the
block in `nix/keys/secure-boot-db.pem`. Media signed with the old key keep
booting on machines that still hold the old certificate; machines enrol the
new one from the next release's stick. There is no revocation list (dbx
updates need a KEK the owner holds, which LosOS deliberately does not ask
for), so a rotation works only when owners are told to enrol the new certificate.

Rotate whenever the key may have been readable outside the environment,
for example while it was still a repository secret. Overwrite the
environment secret with the new key, then delete the old copy everywhere
else (`gh secret delete SECURE_BOOT_DB_KEY --repo dasmatus/losos` for a
repository-level one). While `nix/keys/secure-boot-db.pem` carries no
certificate, no firmware trusts any LosOS key, so a rotation then needs no
announcement and affects no machine.

## Verifying what CI published

```sh
R=https://github.com/dasmatus/losos/releases/download/<tag>
curl -fsSLO $R/SHA256SUMS $R/SHA256SUMS.sig $R/losos-secure-boot-db.pem $R/losos-installer-<tag>.iso
openssl dgst -sha256 -verify <(openssl x509 -pubkey -noout -in losos-secure-boot-db.pem) \
  -signature SHA256SUMS.sig SHA256SUMS
sha256sum -c --ignore-missing SHA256SUMS
nix run .#losos-sign-iso -- verify --cert losos-secure-boot-db.pem losos-installer-<tag>.iso
openssl x509 -in losos-secure-boot-db.pem -noout -fingerprint -sha256   # matches the release notes and nix/keys/
```

## What the test proves without this key

`nix/tests/secure-boot.nix` (`nix build .#checks.x86_64-linux.losos-secure-boot`,
needs KVM to be quick) generates a temporary PK, KEK and db in the build
sandbox, enrols them into OVMF's variable store with `virt-fw-vars` beside
Microsoft's two KEK and five db certificates, signs
the real ISO with the temporary db key through the same `losos-sign-iso`,
and boots it under OVMF's Secure Boot build: the installer's first line
reads *Secure Boot: enabled*, `bootctl status` says *enabled (user)*, the
firmware's `SecureBoot` variable is 1, and `db` holds the test certificate
next to Microsoft's. Ubuntu's Microsoft-signed shim starts on the same
firmware and is refused once Microsoft's certificates are removed. It then
checks that the firmware refuses the medium under Microsoft-only keys, refuses
a copy with one byte of the loader changed and refuses the unsigned build, and
that stage 1 stops a copy with one bit of the system image
changed. The screenshots are in the check's output. None of that key
material is the production key, and none of it is committed.
