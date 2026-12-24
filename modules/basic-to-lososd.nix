# What every request for a page without JavaScript (/basic/,
# backend/plugins/basic/) carries to lososd: the page's cookies as headers,
# set from the cookies alone, whatever the client sent.
# Only nginx's `losos-manage.invalid` server (modules/proxy/manage.nix) may tell
# lososd a call came through an edge, so those headers are cleared.
''
  proxy_set_header X-Real-IP $remote_addr;
  proxy_set_header X-Losos-Via-Edge "";
  proxy_set_header X-Losos-Edge "";
  proxy_set_header X-Losos-Basic-Prefs $cookie_losos_basic;
  proxy_set_header X-Losos-Basic-Flash $cookie_losos_basic_flash;
  proxy_set_header X-Losos-Basic-Job $cookie_losos_basic_job;
  proxy_set_header X-Losos-Basic-Setup $cookie_losos_basic_setup;
  proxy_set_header X-Losos-Basic-Host $http_host;
''
