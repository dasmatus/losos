---
title: Certificate warning
sidebar_position: 4
slug: /troubleshooting/certificate-warning
---

# Certificate warning

<div className="losos-symptom">

**What you see:** "Your connection is not private", "Warning: potential
security risk ahead", `NET::ERR_CERT_AUTHORITY_INVALID`, or a padlock with a
line through it, on an `https://` address of the box.

</div>

## Why

The box signs its own certificate, because no public authority can issue
one for a `.local` name. Until you tell your browser to trust that
certificate, every `https://` page warns. Plain `http://<address>` never
warns and is fine on your own LAN. HTTPS matters for passkeys, and it keeps
the password from crossing the network in the clear.

## The fix: install the certificate once per computer

The wizard's first step hands out the certificate. After setup the box still
serves it, to the LAN only:

<img src={require("../img/wizard-step1-trust.png").default} alt="The wizard's certificate step: the device picker, the download, and how to check the file." width="520" />

1. Download `http://<address>/setup/losos-ca.crt`.
2. Compare the file's fingerprint with the one on the **box's own screen**.
   Do not use a fingerprint you read over plain `http://`: whatever could
   swap the file could swap that too.
3. If they match, add the file as a trusted certificate authority. On macOS
   that is Keychain Access. On Windows, open the file and install it into
   Trusted Root Certification Authorities. Firefox has its own certificate
   settings, Chrome on Linux has them too, and a phone has its security
   settings.
4. **Restart the browser** and open `https://<name>.local`.

## Still warning after installing

- **You opened `https://<address>`.** The certificate is for `<name>.local`
  only, so an IP address always warns. Use the name, or plain `http://` with
  the address.
- **Firefox on Linux** keeps its own store per profile. Import the
  certificate again in a profile you create later.
- **The box was reinstalled** or its name changed, so it has a new
  certificate. Install the new one the same way. The old entry does no harm.
- **The certificate expired.** It is valid for two years from the install.
  The box makes a new one when it runs out. Install that one the same way.
- **Chrome says the certificate is "not valid for this name"** after a
  rename: same cause, same fix.

## Installing LosOS as an app

A browser that does not trust the certificate will not install LosOS as an
app. Chrome and Edge make a shortcut instead: it opens in a window with
"Not secure" in its bar, and pages do not open offline. LosOS shows a
**Trust this box** banner in that case, which opens the same step as the
wizard. Install the certificate, restart the browser, remove the shortcut,
and install LosOS again.

## Should I just click through?

On your own LAN, for a box you installed yourself, clicking through once is
not dangerous. But once you tell a browser to ignore the warning, it also
ignores a real attacker on the same Wi-Fi, and it does not offer passkeys.
Install the certificate instead. It takes a few clicks, once.
