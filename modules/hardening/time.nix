# The clock, from servers that prove who they are: chrony with Network Time
# Security in place of systemd-timesyncd, whose plain NTP anyone on the path
# can answer. A wrong clock makes expired certificates valid and
# authenticator codes fail.
{ lib, config, ... }:

lib.mkIf config.losos.hardening.enable {
  services.chrony = {
    enable = true;
    enableNTS = true;
    # Run by different organisations, so no one of them sets the time alone
    # (minsources).
    servers = [
      "time.cloudflare.com"
      "ntppool1.time.nl"
      "nts.netnod.se"
      "ptbtime1.ptb.de"
      "time.dfm.dk"
    ];
    extraConfig = ''
      minsources 2
      authselectmode require
      # A box with a flat clock battery starts in the past, where no
      # certificate is valid yet, and has no shell to set the clock from.
      # The dates are not checked until the first update; the names and the
      # signatures always are.
      nocerttimecheck 1
      # chronyc works over the socket only root and chrony open.
      cmdport 0
    '';
  };
}
