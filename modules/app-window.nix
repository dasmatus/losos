# The LosOS app's window has no title bar, so the web UI holds its buttons.
# nginx knows the app by its user agent (admin-ui/app/src-tauri/src/agent.rs:
# "LosOSApp/<version> (page)", or "(system)" on macOS, which keeps its own
# buttons) and answers it with the cookie `losos_app`, which
# admin-ui/app/src/theme-boot.ts turns into the space for them before the
# page is drawn. Every other browser gets no header, for add_header sends
# none for an empty value. The cookie opens nothing: it is a layout.
{ config, lib, ... }:
{
  config = lib.mkIf config.losos.admin.enable {
    services.nginx = {
      appendHttpConfig = ''
        map $http_user_agent $losos_app_window {
            default "";
            "~ LosOSApp/[0-9.]+ \(page\)" "losos_app=page; Path=/; SameSite=Lax";
            "~ LosOSApp/[0-9.]+ \(system\)" "losos_app=system; Path=/; SameSite=Lax";
        }
      '';
      virtualHosts."losos-front".extraConfig = ''
        add_header Set-Cookie $losos_app_window always;
      '';
    };
  };
}
